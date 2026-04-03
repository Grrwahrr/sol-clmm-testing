import "zx/globals";
import { parse as parseToml } from "@iarna/toml";

process.env.FORCE_COLOR = 3;
process.env.CARGO_TERM_COLOR = "always";

export const workingDirectory = (await $`pwd`.quiet()).toString().trim();

export function getAllProgramIdls() {
  return getAllProgramFolders().map((folder) =>
    path.join(workingDirectory, folder, "idl.json"),
  );
}

export function getExternalProgramOutputDir() {
  const config = getCargoMetadata()?.solana?.["external-programs-output"];
  return path.join(workingDirectory, config ?? "target/deploy");
}

export function getExternalProgramAddresses() {
  const addresses = getProgramFolders().flatMap(
    (folder) =>
      getCargoMetadata(folder)?.solana?.["program-dependencies"] ?? [],
  );
  return Array.from(new Set(addresses));
}

export function getExternalAccountAddresses() {
  const addresses = getProgramFolders().flatMap(
    (folder) =>
      getCargoMetadata(folder)?.solana?.["account-dependencies"] ?? [],
  );
  return Array.from(new Set(addresses));
}

let didWarnAboutMissingPrograms = false;
export function getProgramFolders() {
  let programs;

  if (process.env.PROGRAMS) {
    try {
      programs = JSON.parse(process.env.PROGRAMS);
    } catch (error) {
      programs = process.env.PROGRAMS.split(/\s+/);
    }
  } else {
    programs = getAllProgramFolders();
  }

  const filteredPrograms = programs.filter((program) =>
    fs.existsSync(path.join(workingDirectory, program)),
  );

  if (
    filteredPrograms.length !== programs.length &&
    !didWarnAboutMissingPrograms
  ) {
    didWarnAboutMissingPrograms = true;
    programs
      .filter((program) => !filteredPrograms.includes(program))
      .forEach((program) => {
        echo(chalk.yellow(`Program not found: ${workingDirectory}/${program}`));
      });
  }

  return filteredPrograms;
}

export function getAllProgramFolders() {
  return getCargo().workspace.members.filter((member) =>
    (getCargo(member).lib?.["crate-type"] ?? []).includes("cdylib"),
  );
}

export function getCargo(folder) {
  return parseToml(
    fs.readFileSync(
      path.join(workingDirectory, folder ? folder : ".", "Cargo.toml"),
      "utf8",
    ),
  );
}

export function getCargoMetadata(folder) {
  const cargo = getCargo(folder);
  return folder ? cargo?.package?.metadata : cargo?.workspace?.metadata;
}

export function getSolanaVersion() {
  return getCargoMetadata()?.cli?.solana;
}

export function getToolchain(operation) {
  return getCargoMetadata()?.toolchains?.[operation];
}

export function getToolchainArgument(operation) {
  const channel = getToolchain(operation);
  return channel ? `+${channel}` : "";
}

export function cliArguments() {
  return process.argv.slice(3);
}

export function popArgument(args, arg) {
  const index = args.indexOf(arg);
  if (index >= 0) {
    args.splice(index, 1);
  }
  return index >= 0;
}

export function partitionArguments(args, delimiter) {
  const index = args.indexOf(delimiter);
  return index >= 0
    ? [args.slice(0, index), args.slice(index + 1)]
    : [args, []];
}

export async function getInstalledSolanaVersion() {
  try {
    const { stdout } = await $`solana --version`.quiet();
    return stdout.match(/(\d+\.\d+\.\d+)/)?.[1];
  } catch (error) {
    return "";
  }
}

// ────────────────────────────────────────────────────────────────────────────────
// Shared Program Deployment Utilities
// ────────────────────────────────────────────────────────────────────────────────

export function getProgramDeploymentInfo(folder) {
  const cargo = getCargo(folder);
  const name = cargo.package.name.replace(/-/g, "_");
  const binaryDir = path.join(workingDirectory, "target", "deploy");

  return {
    name: cargo.package.name,
    programId: cargo.package.metadata.solana["program-id"],
    deployPath: path.join(binaryDir, `${name}.so`),
    keypairPath: path.join(binaryDir, `${name}-keypair.json`),
  };
}

export async function isProgramOnChain(programId) {
  try {
    await $`solana program show ${programId} --output json`.quiet();
    return true;
  } catch {
    return false;
  }
}

// ────────────────────────────────────────────────────────────────────────────────
// Shared Token Utilities
// ────────────────────────────────────────────────────────────────────────────────

export async function createTokens({
  tokensToCreate,
  tokenDataFile,
  mintSupply = false,
  force = false,
}) {
  if (!force && fs.existsSync(tokenDataFile)) {
    echo(
      chalk.yellow(`Token file ${tokenDataFile} exists. Skipping creation.`),
    );
    return JSON.parse(fs.readFileSync(tokenDataFile));
  }

  const createdTokens = [];

  for (const token of tokensToCreate) {
    try {
      // Create token mint
      const createMint =
        await $`spl-token create-token --decimals ${token.decimals}`;
      const mintPubkey = parseTokenAddress(createMint.stdout);

      // Create ATA if needed
      let ataAddress;
      if (mintSupply) {
        const createAcct = await $`spl-token create-account ${mintPubkey}`;
        ataAddress = parseAccountAddress(createAcct.stdout);
      }

      // Mint initial supply if specified
      if (mintSupply && token.amount) {
        const baseUnits = BigInt(
          Math.floor(Number(token.amount) * 10 ** token.decimals),
        );
        await $`spl-token mint ${mintPubkey} ${baseUnits.toString()} ${ataAddress}`;
      }

      createdTokens.push({
        ...token,
        mint: mintPubkey,
        ...(ataAddress && { associatedAccount: ataAddress }),
      });
    } catch (error) {
      echo(
        chalk.red(
          `Token creation failed for ${token.symbol}: ${error.message}`,
        ),
      );
    }
  }

  fs.writeFileSync(tokenDataFile, JSON.stringify(createdTokens));
  return createdTokens;
}

export function parseTokenAddress(output) {
  return output
    .split("\n")
    .find(
      (line) =>
        line.startsWith("Creating token") || line.startsWith("Address:"),
    )
    .split(/\s+/)[2]
    .trim();
}

export function parseAccountAddress(output) {
  return output
    .split("\n")
    .find((line) => line.startsWith("Creating account"))
    .split(/\s+/)[2]
    .trim();
}

// ────────────────────────────────────────────────────────────────────────────────
// Balance Utilities
// ────────────────────────────────────────────────────────────────────────────────

export async function ensureBalance(minBalance, airdropAmount) {
  const address = (await $`solana address`).stdout.trim();
  const balance = await getSolBalance(address);

  if (balance < minBalance) {
    echo(
      chalk.yellow(
        `Low balance (${balance} SOL). Airdropping ${airdropAmount} SOL...`,
      ),
    );
    await $`solana airdrop ${airdropAmount} ${address}`;
  }
}

export async function getSolBalance(address) {
  const balanceStr = (await $`solana balance ${address} --lamports`).stdout;
  return parseFloat(balanceStr.split(" ")[0]);
}

export async function getOrCreateTestWallet(airdrop) {
  let feePayer;

  try {
    feePayer = (await $`solana address`).stdout.trim();
  } catch {
    echo(chalk.yellow(`No default signer found → generating test-wallet.json`));
    await $`solana-keygen new --no-passphrase -o test-wallet.json`;
    await $`solana config set --keypair test-wallet.json`;
    feePayer = (await $`solana address`).stdout.trim();
    echo(chalk.green(`Generated and using ${feePayer} as fee-payer.`));
  }

  if (airdrop > 0) {
    echo(chalk.blue(`\nAirdropping ${airdrop} SOL to ${feePayer}`));
    await $`solana airdrop ${airdrop} ${feePayer}`;
  }
}

// ────────────────────────────────────────────────────────────────────────────────
// Program Loading Utilities
// ────────────────────────────────────────────────────────────────────────────────

export function getPrograms() {
  const binaryDir = path.join(workingDirectory, "target", "deploy");
  return getProgramFolders().map((folder) => {
    const info = getProgramDeploymentInfo(folder);
    return {
      programId: info.programId,
      deployPath: info.deployPath,
    };
  });
}

export function getExternalPrograms() {
  const binaryDir = getExternalProgramOutputDir();
  return getExternalProgramAddresses().map((address) => ({
    programId: address,
    deployPath: path.join(binaryDir, `${address}.so`),
  }));
}

export function getExternalAccounts() {
  const binaryDir = getExternalProgramOutputDir();
  return getExternalAccountAddresses().map((address) => ({
    account: address,
    deployPath: path.join(binaryDir, `${address}.json`),
  }));
}

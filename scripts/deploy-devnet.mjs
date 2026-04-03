#!/usr/bin/env zx
import "zx/globals";
import {
  ensureBalance,
  getProgramDeploymentInfo,
  isProgramOnChain,
  createTokens,
  getProgramFolders,
} from "./utils.mjs";
import { tokensToMint } from "./test_tokens.mjs";

const DEVNET_CONFIG = {
  minSolBalance: 1,
  airdropAmount: 2,
  tokenDataFile: "test-tokens-devnet.json",
  tokensToCreate: tokensToMint,
};

async function main() {
  // Set network
  await $`solana config set --url devnet`;

  // Check balance
  await ensureBalance(DEVNET_CONFIG.minSolBalance, DEVNET_CONFIG.airdropAmount);

  // Deploy programs
  for (const folder of getProgramFolders()) {
    const { name, programId, deployPath, keypairPath } =
      getProgramDeploymentInfo(folder);
    const isDeployed = await isProgramOnChain(programId);
    const action = isDeployed ? "Upgrading" : "Deploying";
    echo(chalk.blue(`\n${action} ${name} (${programId})`));

    const command = [
      "solana program deploy",
      deployPath,
      "--program-id",
      keypairPath,
      isDeployed && "--upgrade",
    ]
      .filter(Boolean)
      .join(" ");

    await $`${command}`;
    echo(
      chalk.green(
        `✓ Successfully ${isDeployed ? "upgraded" : "deployed"} ${name}`,
      ),
    );
  }

  // Create tokens
  await createTokens({
    tokensToCreate: DEVNET_CONFIG.tokensToCreate,
    tokenDataFile: DEVNET_CONFIG.tokenDataFile,
    mintSupply: true,
  });
}

main().catch((err) => {
  echo(chalk.red("Deployment failed:"), err);
  process.exit(1);
});

#!/usr/bin/env zx
import "zx/globals";
import * as k from "kinobi";
import { rootNodeFromAnchor } from "@kinobi-so/nodes-from-anchor";
import { renderVisitor as renderJavaScriptVisitor } from "@kinobi-so/renderers-js";
import { renderVisitor as renderRustVisitor } from "@kinobi-so/renderers-rust";
import { getCargo } from "./utils.mjs";

// Get IDLs from target/idl directory
const IDL_DIR = path.join(process.cwd(), "target", "idl");

// Cargo info
const cargo = getCargo("program");
const programName = cargo.package.name.replace(/-/g, "_");
const programId = cargo.package.metadata.solana["program-id"];

const getAllProgramIdls = () => {
  return fs
    .readdirSync(IDL_DIR)
    .filter((file) => file.endsWith(".json"))
    .map((file) => path.join(IDL_DIR, file));
};

// Load IDLs with error handling
try {
  const idls = getAllProgramIdls();
  if (idls.length === 0) {
    throw new Error(`No IDL files found in ${IDL_DIR}`);
  }

  const kinobi = k.createFromRoot(
    rootNodeFromAnchor(require(idls[0])),
    idls.slice(1).map((idl) => rootNodeFromAnchor(require(idl))),
  );

  // Update configuration for CLMM program
  kinobi.update(
    k.updateProgramsVisitor({
      clmm: {
        // Use program name
        name: programName,
        publicKey: programId,
      },
    }),
  );

  // Generate TypeScript client only
  const jsClient = path.join(process.cwd(), "clients", "js");
  kinobi.accept(
    renderJavaScriptVisitor(path.join(jsClient, "src", "generated"), {
      prettierOptions: {
        printWidth: 100,
        singleQuote: true,
        semi: true,
        trailingComma: "es5",
      },
    }),
  );

  echo(chalk.green("Successfully generated TypeScript client!"));
} catch (error) {
  echo(chalk.red("Error generating clients:"));
  echo(error.stack);
  process.exit(1);
}
//
// // Instanciate Kinobi.
// const [idl, ...additionalIdls] = getAllProgramIdls().map((idl) =>
//   rootNodeFromAnchor(require(idl))
// );
// const kinobi = k.createFromRoot(idl, additionalIdls);
//
// // Update programs.
// kinobi.update(
//   k.updateProgramsVisitor({
//     tokenProgram: { name: 'token' },
//   })
// );
//
// // Update accounts.
// kinobi.update(
//   k.updateAccountsVisitor({
//     counter: {
//       seeds: [
//         k.constantPdaSeedNodeFromString('utf8', 'counter'),
//         k.variablePdaSeedNode(
//           'authority',
//           k.publicKeyTypeNode(),
//           'The authority of the counter account'
//         ),
//       ],
//     },
//   })
// );
//
// // Update instructions.
// kinobi.update(
//   k.updateInstructionsVisitor({
//     create: {
//       byteDeltas: [k.instructionByteDeltaNode(k.accountLinkNode('counter'))],
//       accounts: {
//         counter: { defaultValue: k.pdaValueNode('counter') },
//         payer: { defaultValue: k.accountValueNode('authority') },
//       },
//     },
//     increment: {
//       accounts: {
//         counter: { defaultValue: k.pdaValueNode('counter') },
//       },
//       arguments: {
//         amount: { defaultValue: k.noneValueNode() },
//       },
//     },
//   })
// );
//
// // Set account discriminators.
// const key = (name) => ({ field: 'key', value: k.enumValueNode('Key', name) });
// kinobi.update(
//   k.setAccountDiscriminatorFromFieldVisitor({
//     counter: key('counter'),
//   })
// );
//
// // Render JavaScript.
// const jsClient = path.join(__dirname, '..', 'clients', 'js');
// kinobi.accept(
//   renderJavaScriptVisitor(path.join(jsClient, 'src', 'generated'), {
//     prettierOptions: require(path.join(jsClient, '.prettierrc.json')),
//   })
// );
//
// // Render Rust.
// const rustClient = path.join(__dirname, '..', 'clients', 'rust');
// kinobi.accept(
//   renderRustVisitor(path.join(rustClient, 'src', 'generated'), {
//     formatCode: true,
//     crateFolder: rustClient,
//   })
// );

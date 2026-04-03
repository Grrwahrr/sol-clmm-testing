#!/usr/bin/env zx
import "zx/globals";
import { getCargo, getProgramFolders } from "./utils.mjs";

const IDL_OUT_DIR = path.join(process.cwd(), "target", "idl");

getProgramFolders().forEach((folder) => {
  const cargo = getCargo(folder);
  const programName = cargo.package.name.replace(/-/g, "_");
  const programId = cargo.package.metadata.solana["program-id"];

  echo(`Generating IDL for ${folder}...`);

  // Use direct shank CLI call instead of library
  $`cd interface && \
    shank idl \
    --out-dir ${IDL_OUT_DIR} \
    --out-filename  ${programName}.json \
    -p ${programId || "NOT_FOUND"}`;
});

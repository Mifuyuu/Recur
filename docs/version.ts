import { readFileSync } from "node:fs";

/** The version of Recur, as Cargo.toml has it. */
export const version = "v" + readFileSync(new URL("../Cargo.toml", import.meta.url), "utf8").match(/^version = "(.+)"/m)![1];

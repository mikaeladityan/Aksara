import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

import { missingKeys, requiredKeys, workflowEnvKeys } from "./check-ci-env";

const config = `
let token_key = required("TOKEN_KEY")?;
let secret = bff_secret(required("ADMIN_BFF_SECRET")?)?;
database_url: SecretString::from(required("DATABASE_URL")?),
listen_addr: optional("LISTEN_ADDR", "0.0.0.0:3000")
`;

const workflow = `name: ci
env:
  CARGO_TERM_COLOR: always
  # a comment line
  DATABASE_URL: postgres://x
  TOKEN_KEY: abc

jobs:
  changes:
    env:
      ADMIN_BFF_SECRET: not-the-top-level-block
`;

test("requiredKeys lists required() calls only", () => {
    expect(requiredKeys(config)).toEqual(["TOKEN_KEY", "ADMIN_BFF_SECRET", "DATABASE_URL"]);
});

test("workflowEnvKeys reads the top-level env block and stops at the first other key", () => {
    expect(workflowEnvKeys(workflow)).toEqual(["CARGO_TERM_COLOR", "DATABASE_URL", "TOKEN_KEY"]);
});

test("missingKeys names a required key the workflow env block lacks", () => {
    expect(missingKeys(config, workflow)).toEqual(["ADMIN_BFF_SECRET"]);
});

test("the repo workflow sets every required key of Config::from_env", () => {
    const missing = missingKeys(
        readFileSync("apps/core-api/src/config.rs", "utf8"),
        readFileSync(".github/workflows/ci.yml", "utf8"),
    );
    expect(missing).toEqual([]);
});

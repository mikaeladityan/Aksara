import { expect, test } from "vitest";
import { uatDatabase } from "./uat-database.ts";

test("takes the connection parts of a local UAT database (FQ06)", () => {
  expect(uatDatabase("postgres://me:s%40cret@localhost:5433/aksara_dev_uat_portal_auth")).toEqual({
    PGHOST: "localhost",
    PGPORT: "5433",
    PGUSER: "me",
    PGPASSWORD: "s@cret",
    PGDATABASE: "aksara_dev_uat_portal_auth",
  });
  expect(uatDatabase("postgres://me@127.0.0.1/x_uat_y")).toMatchObject({ PGPORT: "5432" });
});

test.each([
  ["no value", undefined],
  ["not a UAT database", "postgres://me@localhost/aksara_dev"],
  ["a UAT word outside the name", "postgres://a_uat_b@localhost/aksara_dev?x=_uat_"],
  ["another machine", "postgres://me@db.example.test/aksara_dev_uat_x"],
  // libpq lets these move the connection somewhere else.
  ["a host in the query", "postgres://me@localhost/x_uat_y?host=db.example.test"],
])("refuses %s", (_, url) => {
  expect(() => uatDatabase(url)).toThrow();
});

test("the refusal holds no value of the address (S03)", () => {
  expect(() => uatDatabase("postgres://me:hunter2@db.example.test/aksara_dev")).toThrow(
    /^(?!.*hunter2)(?!.*db\.example).*$/,
  );
});

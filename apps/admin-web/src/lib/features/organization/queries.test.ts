import { afterEach, expect, test, vi } from "vitest";
import {
  choices,
  optionKeys,
  optionLabels,
  organizationKeys,
  organizationOptions,
  permissionKeys,
  permissionRegistryOptions,
  positionKeys,
  positionListOptions,
  roleKeys,
  roleOptions,
} from "./queries.ts";

afterEach(() => vi.unstubAllGlobals());

test("each read has its key", () => {
  expect(organizationOptions().queryKey).toEqual(organizationKeys.all);
  expect(organizationKeys.all).toEqual(["organization"]);
  expect(positionListOptions().queryKey).toEqual(positionKeys.all);
  expect(positionKeys.all).toEqual(["positions"]);
  expect(roleOptions("r1").queryKey).toEqual(["roles", "detail", "r1"]);
  expect(roleKeys.all).toEqual(["roles"]);
  expect(permissionRegistryOptions().queryKey).toEqual(permissionKeys.all);
  expect(optionKeys.kind("role")).toEqual(["options", "role"]);
});

const choice = { id: "r1", label: "Ops · Staf", hint: "Direksi / Ops" };
const answer = () => {
  const fetch = vi.fn(async () => Response.json({ items: [choice, { ...choice, hint: null }] }));
  vi.stubGlobal("fetch", fetch);
  return fetch;
};
const asked = (fetch: ReturnType<typeof answer>) =>
  (fetch.mock.calls as unknown as [string][]).map(([url]) => url); // reason: the mock takes no parameter

test("a choice searches the Roles and keeps the path as its hint", async () => {
  const fetch = answer();
  await expect(choices("role")("keu")).resolves.toEqual([choice, { ...choice, hint: undefined }]);
  await choices("role")();
  expect(asked(fetch)).toEqual(["/bff/options/role?q=keu", "/bff/options/role?"]);
});

test("the labels of chosen ids come in one call, and none needs no call", async () => {
  const fetch = answer();
  await expect(optionLabels("role", [])).resolves.toEqual([]);
  await optionLabels("role", ["a", "b"]);
  expect(asked(fetch)).toEqual(["/bff/options/role?ids=a%2Cb"]);
});

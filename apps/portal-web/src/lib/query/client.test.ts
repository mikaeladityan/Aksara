// Two accounts in one tab (FD05): the loads of the pages keep the query client, so they must clear it.
import { QueryClient } from "@tanstack/svelte-query";
import { expect, test } from "vitest";
import { load as appLoad } from "../../routes/(app)/+layout.ts";
import { load as loginLoad } from "../../routes/login/+page.ts";

const KEY = ["sessions", "list"];

function tab() {
  const queryClient = new QueryClient();
  const parent = async () => ({ queryClient });
  return {
    queryClient,
    signedInAs: (id: string) => appLoad({ parent, data: { actor: { id } } } as never), // reason: the load reads these two
    signInPage: () => loginLoad({ parent, data: {} } as never), // reason: the load reads these two
  };
}

test("the second account finds no data of the first", async () => {
  const { queryClient, signedInAs } = tab();
  await signedInAs("budi");
  queryClient.setQueryData(KEY, "rows of budi");

  await signedInAs("budi");
  expect(queryClient.getQueryData(KEY)).toBe("rows of budi");
  await signedInAs("sari");
  expect(queryClient.getQueryData(KEY)).toBeUndefined();
});

test("the sign-in page keeps no data of the last person", async () => {
  const { queryClient, signedInAs, signInPage } = tab();
  await signedInAs("budi");
  queryClient.setQueryData(KEY, "rows of budi");

  await signInPage();
  expect(queryClient.getQueryData(KEY)).toBeUndefined();
});

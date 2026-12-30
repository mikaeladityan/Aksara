<script lang="ts">
  import { createQuery, keepPreviousData } from "@tanstack/svelte-query";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { can } from "#lib/generated/operations.ts";
  import DivisionForm from "#lib/features/divisions/components/division-form.svelte";
  import DivisionTable from "#lib/features/divisions/components/division-table.svelte";
  import type { DivisionRow } from "#lib/features/divisions/divisions.server.ts";
  import { DIVISION_STATUS } from "#lib/features/divisions/labels.ts";
  import { divisionKeys, divisionListOptions } from "#lib/features/divisions/queries.ts";
  import { createDivisionForm } from "#lib/features/divisions/schema.ts";
  import { toQuery } from "#lib/query/bff.ts";
  import { useRefresh } from "#lib/query/tabs.ts";
  import Alert from "#ui/alert.svelte";
  import Button from "#ui/button.svelte";
  import Field from "#ui/field.svelte";
  import Sheet from "#ui/sheet.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const refresh = useRefresh();
  // A function, so a new `data.search` is a new query. Never destructure the result: it would stop to update.
  const divisions = createQuery(() => ({
    ...divisionListOptions(data.search),
    placeholderData: keepPreviousData,
  }));
  const canCreate = $derived(can(data.actor, "POST /admin/divisions"));

  let editing = $state<DivisionRow>();
  let dirty = $state(false);

  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data.createForm, {
    validators: zod4Client(createDivisionForm),
    invalidateAll: false,
    onUpdated: ({ form: result }) => {
      if (result.message?.type !== "success") return;
      toast.success(result.message.text);
      refresh(divisionKeys.all);
    },
  });

  /** A new filter starts at the first page, so it drops the cursor. */
  function filter(status: string) {
    const query = toQuery({ ...data.search, cursor: undefined, status });
    // `reset: false` keeps the focus on the filter and the scroll position.
    void goto(resolve(`divisions?${query}`), { replace: true, reset: false });
  }
</script>

<svelte:head><title>Divisi · Aksara Admin</title></svelte:head>
<main class="flex flex-col gap-5 p-4">
  <h1 class="text-2xl font-bold">Divisi</h1>

  <div role="group" aria-label="Status" class="flex gap-2">
    {#each [["", "Semua"], ...Object.entries(DIVISION_STATUS)] as [value, label] (value)}
      <Button
        variant={(data.search.status ?? "") === value ? "default" : "outline"}
        aria-pressed={(data.search.status ?? "") === value}
        onclick={() => filter(value ?? "")}
      >
        {label}
      </Button>
    {/each}
  </div>

  {#if divisions.data && divisions.data.items.length > 0}
    <DivisionTable
      rows={divisions.data.items}
      dimmed={divisions.isPlaceholderData}
      canEdit={canCreate}
      onEdit={(row) => (editing = row)}
    />
  {:else if divisions.data}
    <p class="text-sm">
      {data.search.status ? "Tidak ada divisi yang cocok." : "Belum ada divisi."}
    </p>
  {:else if divisions.isError}
    <Alert tone="error" role="alert">
      Data belum bisa dimuat.
      {#snippet action()}<Button variant="outline" onclick={() => divisions.refetch()}>
          Coba lagi
        </Button>{/snippet}
    </Alert>
  {:else}
    <p class="text-sm" aria-busy="true">Memuat…</p>
  {/if}

  {#if canCreate}
    <form
      method="POST"
      action="?/create"
      {@attach fromAction(enhance)}
      class="flex max-w-md flex-col gap-3"
      aria-label="Tambah divisi"
    >
      <Field
        label="Nama divisi baru"
        name="name"
        bind:value={$form.name}
        errors={$errors.name}
        required
      />
      {#if $message?.type === "error"}<Alert tone="error" role="alert">{$message.text}</Alert>{/if}
      <Button type="submit" disabled={$submitting}>Tambah</Button>
    </form>
  {/if}
</main>

<Sheet
  open={editing !== undefined}
  title="Ubah divisi"
  {dirty}
  onClose={() => (editing = undefined)}
>
  {#snippet children(close)}
    {#if editing}
      <DivisionForm
        row={editing}
        data={data.editForm}
        onDone={() => (editing = undefined)}
        onCancel={close}
        onDirty={(value) => (dirty = value)}
      />
    {/if}
  {/snippet}
</Sheet>

<script lang="ts">
  // The draft of one Role, its save, and the questions around it.
  import { DiscardDialog } from "@aksara/ui/discard-dialog";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { StaleBanner } from "@aksara/ui/stale-banner";
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import InfoIcon from "@lucide/svelte/icons/info";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { defaults, superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4, zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import PermissionConfirm from "#lib/features/organization/components/permission-confirm.svelte";
  import PermissionCopy from "#lib/features/organization/components/permission-copy.svelte";
  import PermissionFooter from "#lib/features/organization/components/permission-footer.svelte";
  import PermissionHeader from "#lib/features/organization/components/permission-header.svelte";
  import PermissionModules from "#lib/features/organization/components/permission-modules.svelte";
  import PermissionToolbar from "#lib/features/organization/components/permission-toolbar.svelte";
  import { reasonField } from "#lib/features/organization/common.ts";
  import { jabatanName } from "#lib/features/organization/labels.ts";
  import type { RoleDetail } from "#lib/features/organization/organization.server.ts";
  import type { PermissionMessage } from "#lib/features/organization/permission-actions.server.ts";
  import {
    applyLevel,
    diff,
    toggle,
    type Level,
  } from "#lib/features/organization/permission-draft.ts";
  import { MANAGE_ORG } from "#lib/features/organization/permission-labels.ts";
  import { roleKeys } from "#lib/features/organization/queries.ts";
  import { setPermissionsForm } from "#lib/features/organization/schema.ts";
  import { structureKeys } from "#lib/query/structure.ts";
  import { useRefresh } from "#lib/query/tabs.ts";

  type Group = { module: string; keys: readonly string[] };
  type Props = {
    role: RoleDetail;
    groups: Group[];
    actor: { role_id: string; permissions: readonly string[] };
    copy: boolean;
    gone: boolean;
    onFetch: () => Promise<RoleDetail | undefined>;
    onCancel: () => void;
    onDone: () => void;
  };
  let { role, groups, actor, copy: autoCopy, gone, onFetch, onCancel, onDone }: Props = $props();
  const refresh = useRefresh();

  // The keys and the version that this draft started from: only "Muat ulang" replaces them (OR11).
  // svelte-ignore state_referenced_locally
  let base = $state.raw({ permissions: [...role.permissions], version: role.version });

  type Values = z.infer<typeof setPermissionsForm>;
  // svelte-ignore state_referenced_locally
  const start: Values = {
    id: role.id,
    permissions: [...role.permissions],
    reason: "",
    version: role.version,
  };

  let confirmed = false; // not state: nothing renders it
  let asking = $state.raw<
    { kind: "own" } | { kind: "dependents"; key: string; others: string[] }
  >();
  let formElement = $state<HTMLFormElement>();

  const { form, errors, enhance, submitting, message, reset } = superForm(
    {
      ...defaults(zod4(setPermissionsForm), { id: "set-permissions" }),
      data: start,
    } as SuperValidated<Values, PermissionMessage>,
    {
      id: "set-permissions",
      validators: zod4Client(setPermissionsForm),
      dataType: "json",
      resetForm: false,
      invalidateAll: false,
      applyAction: false,
      onSubmit: ({ cancel }) => {
        // The second question comes after a filled reason, so the form's own check stays first.
        if (!confirmed && losesOwn && reasonField.safeParse($form.reason).success) {
          cancel();
          asking = { kind: "own" };
        }
        confirmed = false;
      },
      onUpdated: ({ form: result }) => {
        if (!result.message) return;
        if (result.message.type === "error") {
          refresh(...structureKeys);
          return;
        }
        toast.success(result.message.text);
        refresh(...structureKeys);
        onDone();
      },
      onError: ({ result }) => {
        $message = { type: "error", text: result.error.message };
        // A dead session: the read then goes to the sign-in.
        refresh(roleKeys.detail(role.id));
      },
    },
  );

  const draft = $derived($form.permissions);
  const changes = $derived(diff(base.permissions, draft));
  const dirty = $derived(changes.added.length + changes.removed.length > 0);
  const own = $derived(role.id === actor.role_id);
  const losesOwn = $derived(
    own && base.permissions.includes(MANAGE_ORG) && !draft.includes(MANAGE_ORG),
  );
  const stale = $derived($message?.code === "stale_version");
  const behind = $derived(role.version !== base.version);
  const refused = $derived($message?.keys ?? []);
  const total = $derived(groups.reduce((sum, group) => sum + group.keys.length, 0));

  let search = $state("");
  let automatic = $state.raw<string[]>([]);
  let notice = $state("");
  let reloading = $state(false);

  export const isDirty = () => dirty || $form.reason.trim() !== "";

  function setDraft(next: string[]) {
    $form.permissions = next;
  }

  function press(key: string) {
    const checked = !draft.includes(key);
    const result = toggle(draft, key, checked);
    if (result.dependents.length > 0) {
      asking = { kind: "dependents", key, others: result.dependents };
      return;
    }
    automatic = [...automatic, ...result.added];
    setDraft(result.draft);
  }

  function level(group: Group, next: Level) {
    setDraft(applyLevel(group, next, draft));
  }

  function answerQuestion() {
    const question = asking;
    asking = undefined;
    if (question?.kind === "dependents") {
      setDraft(toggle(draft, question.key, false, true).draft);
    } else if (question) {
      confirmed = true;
      formElement?.requestSubmit();
    }
  }

  function applyCopy(next: string[] | undefined, text: string) {
    if (next) {
      setDraft(next);
      automatic = [];
    }
    notice = text;
  }

  function reload() {
    if (isDirty()) reloading = true;
    else void load();
  }

  async function load() {
    reloading = false;
    const latest = await onFetch();
    if (!latest) return;
    base = { permissions: [...latest.permissions], version: latest.version };
    automatic = [];
    notice = "";
    // Without `data`: superforms keeps a field of `data` tainted.
    reset({
      newState: {
        id: latest.id,
        permissions: [...latest.permissions],
        reason: "",
        version: latest.version,
      },
    });
    $message = undefined;
  }
</script>

<PermissionHeader
  title="Hak akses · {jabatanName(role.division.name, role.position.name)}"
  line="Pilih modul, lalu tentukan yang boleh dilakukan Jabatan ini. {role.account_count} akun terpengaruh, berlaku pada permintaan berikutnya."
/>

<div class="flex shrink-0 flex-col gap-2 px-4 pt-4 md:px-5">
  {#if gone}
    <StaleBanner gone onReload={reload} />
  {:else if behind && !stale}
    <StaleBanner onReload={reload} />
  {/if}
  {#if own}
    <Alert variant="info" role="status">
      <InfoIcon aria-hidden="true" />
      <AlertDescription>Anda sedang mengubah jabatan Anda sendiri.</AlertDescription>
    </Alert>
  {/if}
  <PermissionToolbar bind:search chosenCount={draft.length} {total} {notice}>
    {#snippet copy()}
      <PermissionCopy
        roleId={role.id}
        autoOpen={autoCopy}
        stored={base.permissions}
        {actor}
        onCopy={applyCopy}
      />
    {/snippet}
  </PermissionToolbar>
</div>

<PermissionModules
  {groups}
  {search}
  {draft}
  stored={base.permissions}
  {actor}
  {refused}
  refusal={$message?.text}
  onToggle={press}
  onLevel={level}
/>

<form
  method="POST"
  action="?/setPermissions"
  bind:this={formElement}
  {@attach fromAction(enhance)}
  class="flex shrink-0 flex-col gap-2 border-t border-border bg-muted/50 p-4 md:px-5"
>
  <FormAlert
    message={$message?.type === "error" ? $message.text : undefined}
    onReload={stale ? reload : undefined}
  />
  <PermissionFooter
    stored={base.permissions}
    {draft}
    added={automatic}
    bind:reason={$form.reason}
    errors={$errors.reason}
    submitting={$submitting}
    blocked={!dirty || gone}
    {onCancel}
  />
</form>

<PermissionConfirm
  question={asking}
  onConfirm={answerQuestion}
  onCancel={() => (asking = undefined)}
/>
<DiscardDialog open={reloading} onDiscard={load} onCancel={() => (reloading = false)} />

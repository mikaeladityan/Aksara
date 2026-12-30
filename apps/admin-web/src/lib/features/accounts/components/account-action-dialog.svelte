<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { ReasonDialog } from "@aksara/ui/reason-dialog";
  import { ReferenceCombobox } from "@aksara/ui/reference-combobox";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import type { AccountDetail } from "#lib/features/accounts/accounts.server.ts";
  import { ACTIONS, type ActionName } from "#lib/features/accounts/actions.ts";
  import TemporaryPasswordField from "#lib/features/accounts/components/temporary-password-field.svelte";
  import { choices } from "#lib/features/organization/queries.ts";
  import { accountKeys } from "#lib/features/accounts/queries.ts";
  import { moveAccountForm, reasonForm, resetPasswordForm } from "#lib/features/accounts/schema.ts";
  import { keepTypedPassword } from "#lib/features/accounts/temporary-password.ts";
  import { useRefresh } from "#lib/query/tabs.ts";
  import { recordMoved } from "#lib/record-moved.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  export type ActionForms = {
    move: SuperValidated<z.infer<typeof moveAccountForm>, FormMessage>;
    reason: SuperValidated<z.infer<typeof reasonForm>, FormMessage>;
    reset: SuperValidated<z.infer<typeof resetPasswordForm>, FormMessage>;
  };

  // The page mounts this for one action and one opening: the dialog keeps what it was opened with.
  type Props = {
    action: ActionName;
    account: AccountDetail;
    forms: ActionForms;
    onClose: () => void;
    /** After a success. A reset hands over the password that the operator typed. */
    onDone: (password?: string) => void;
  };
  let { action, account, forms, onClose, onDone }: Props = $props();
  const refresh = useRefresh();

  // The dialog is keyed to its action: these values do not change.
  // svelte-ignore state_referenced_locally
  const opened = { action, id: account.id, name: account.name, version: account.version };
  // svelte-ignore state_referenced_locally
  const { move, reason, reset } = forms;

  type Values = { reason: string; role_id?: string; password?: string; version?: number };
  const start =
    opened.action === "move"
      ? { ...move, data: { role_id: "", reason: "", version: opened.version } }
      : opened.action === "resetPassword"
        ? { ...reset, data: { password: "", reason: "" } }
        : { ...reason, data: { reason: "" } };
  const schema =
    opened.action === "move"
      ? moveAccountForm
      : opened.action === "resetPassword"
        ? resetPasswordForm
        : reasonForm;

  let typed: string | undefined; // not state: nothing renders it

  const {
    form: values,
    errors,
    enhance,
    submitting,
    message,
  } = superForm(start as SuperValidated<Values, FormMessage>, {
    // reason: the three forms share the fields of `Values`, and the schema is the one of the action
    id: opened.action,
    validators: zod4Client(schema as z.ZodType<Values, Values>),
    dataType: "json", // `version` stays a number
    resetForm: false,
    invalidateAll: false,
    applyAction: false,
    onSubmit: () => {
      typed = $values.password;
    },
    onUpdate: ({ form: result }) => {
      const failed = !result.valid || result.message?.type === "error";
      if (failed && opened.action === "resetPassword") keepTypedPassword(result.data, typed);
    },
    onUpdated: ({ form: result }) => {
      if (!result.message) return;
      if (result.message.type === "error") {
        // BR23: the record moved on. The page behind the dialog shows it at once.
        if (recordMoved(result.message.code)) {
          refresh(accountKeys.detail(opened.id));
        }
        return;
      }
      toast.success(result.message.text);
      refresh(accountKeys.all);
      onDone(opened.action === "resetPassword" ? typed : undefined);
    },
    onError: ({ result }) => {
      $message = { type: "error", text: result.error.message };
      // A dead session: the read then goes to the sign-in.
      refresh(accountKeys.detail(opened.id));
    },
  });

  const blocked = $derived(recordMoved($message?.code));
  const info = ACTIONS[opened.action];
</script>

<ReasonDialog
  open
  title={info.title(opened.name)}
  consequence={info.consequence}
  verb={info.label}
  variant={info.variant}
  bind:reason={$values.reason}
  reasonError={$errors.reason?.[0]}
  message={$message?.type === "error" ? $message.text : undefined}
  submitting={$submitting}
  {blocked}
  onReload={blocked ? onClose : undefined}
  {onClose}
>
  {#snippet form(body)}
    <form method="POST" action="?/{opened.action}" {@attach fromAction(enhance)}>
      {@render body()}
    </form>
  {/snippet}
  {#snippet fields()}
    {#if opened.action === "move"}
      <Field label="Jabatan" required errors={$errors.role_id}>
        {#snippet children(control)}
          <ReferenceCombobox
            {...control}
            placeholder="Pilih Jabatan"
            search={choices("role")}
            bind:value={$values.role_id}
          />
        {/snippet}
      </Field>
    {:else if opened.action === "resetPassword"}
      <TemporaryPasswordField
        bind:value={() => $values.password ?? "", (next) => ($values.password = next)}
        errors={$errors.password}
      />
    {/if}
  {/snippet}
</ReasonDialog>

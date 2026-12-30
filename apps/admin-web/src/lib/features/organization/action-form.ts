// The settings that every form of the chart and its sheets shares. Call it while the component starts.
import { toast } from "svelte-sonner";
import { superForm, type SuperValidated } from "sveltekit-superforms";
import { zod4Client } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { structureKeys } from "#lib/query/structure.ts";
import { useRefresh } from "#lib/query/tabs.ts";
import { recordMoved } from "#lib/record-moved.ts";
import type { FormMessage } from "#lib/server/form.ts";

type Values = Record<string, unknown>;

export function actionForm<T extends Values>(
  data: SuperValidated<T, FormMessage>,
  { id, schema, onDone }: { id: string; schema: z.ZodType<T, T>; onDone?: () => void },
) {
  const refresh = useRefresh();
  const form = superForm(data, {
    id,
    validators: zod4Client(schema),
    dataType: "json", // `version` stays a number and `parent_id` stays null
    resetForm: false,
    invalidateAll: false,
    applyAction: false,
    onUpdated: ({ form: result }) => {
      if (!result.message) return;
      if (result.message.type === "error") {
        // The record moved on: the screen behind reads it again.
        if (recordMoved(result.message.code)) refresh(...structureKeys);
        return;
      }
      toast.success(result.message.text);
      refresh(...structureKeys);
      onDone?.();
    },
    onError: ({ result }) => {
      form.message.set({ type: "error", text: result.error.message });
      // A dead session: the read then goes to the sign-in.
      refresh(...structureKeys);
    },
  });
  return form;
}

<script lang="ts">
  import { formatDateTime } from "@aksara/web-core/format";
  import type { AccountDetail } from "#lib/features/accounts/accounts.server.ts";
  import { jabatanName } from "#lib/features/organization/labels.ts";
  import { ACCOUNT_STATES } from "#lib/features/accounts/labels.ts";

  type Props = { account: AccountDetail };
  let { account }: Props = $props();

  const cards = $derived([
    {
      title: "Identitas",
      facts: [
        ["Nama", account.name],
        ["Email", account.email],
        ["Dibuat", formatDateTime(account.created_at)],
        ["Login terakhir", account.last_login_at ? formatDateTime(account.last_login_at) : "–"],
      ],
    },
    {
      title: "Jabatan",
      facts: [["Jabatan", jabatanName(account.division.name, account.position.name)]],
    },
    {
      title: "Keamanan",
      facts: [
        ["Status", ACCOUNT_STATES[account.status].label],
        ["Kunci", account.locked ? "Terkunci" : "Tidak terkunci"],
        ["MFA", account.mfa_enrolled ? "Aktif" : "Belum aktif"],
        ["Sesi aktif", String(account.live_session_count)],
        ["Ganti password", account.password_reset_required ? "Menunggu" : "Tidak perlu"],
      ],
    },
  ]);
</script>

<div class="grid gap-4 lg:grid-cols-3">
  {#each cards as card (card.title)}
    <section class="rounded-md border border-border bg-card p-4">
      <h2 class="mb-3 text-base font-bold">{card.title}</h2>
      <dl class="grid gap-3">
        {#each card.facts as [term, value] (term)}
          <div class="min-w-0">
            <dt class="text-[10px] font-extrabold text-muted-foreground uppercase">{term}</dt>
            <dd class="text-sm font-medium break-words">{value}</dd>
          </div>
        {/each}
      </dl>
    </section>
  {/each}
</div>

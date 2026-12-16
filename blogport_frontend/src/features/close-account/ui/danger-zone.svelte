<script lang="ts">
	import { Trash2 } from '@lucide/svelte';
	import { Button, ConfirmDialog } from '$lib/shared/ui';
	import { closeAccount } from '../api/close-account';
	import { consequence, type Holdings } from '../model/consequence';

	/**
	 * The Danger zone — Screen / Account 68:146, J10.
	 *
	 * "Put closure behind its own door. A 'Danger zone' panel at the bottom,
	 * outlined in --st-danger, containing exactly one action." The door is the
	 * shared type-to-confirm dialog, with the username as the thing typed —
	 * J10's own requirement, and the one string nobody types by reflex.
	 *
	 * No frame draws the dialog open, so its words are J10's: the soft-delete
	 * sentence ("Do not promise deletion the backend does not perform") and the
	 * no-reactivation branch, which the UI cannot offer and so must say.
	 *
	 * Closing waits for the server. It is the one write in the console with no
	 * rollback, so there is no optimistic step to roll back from.
	 */
	let {
		username,
		holdings,
		fetchFn = undefined,
		onclosed
	}: {
		username: string;
		/** `null` when the counts could not be had — see `consequence`. */
		holdings: Holdings | null;
		fetchFn?: typeof globalThis.fetch;
		onclosed: () => void;
	} = $props();

	let open = $state(false);
	let working = $state(false);
	let failure = $state<string | undefined>();

	async function close() {
		working = true;
		failure = undefined;

		const result = await closeAccount(fetchFn);

		if (!result.ok) {
			working = false;
			failure = result.message;
			return;
		}

		// Left `working`: the page is about to be replaced, and a button that
		// re-arms for a moment first would invite a second press.
		onclosed();
	}
</script>

<section
	aria-labelledby="danger-heading"
	class="flex flex-col gap-3 rounded-xl border border-st-danger bg-arch-surface p-5"
>
	<h2 id="danger-heading" class="font-mono text-[9px] tracking-[0.9px] text-st-danger uppercase">
		Danger zone
	</h2>
	<p class="text-[12px] leading-[19px] text-arch-headline">{consequence(holdings)}</p>
	<p class="text-[10.5px] text-arch-muted max-md:hidden">
		You will be asked to type your username to confirm. Reopening requires contacting support.
	</p>
	<div class="max-md:[&>*]:w-full">
		<Button kind="danger" label="Close my account" onclick={() => (open = true)}>
			{#snippet icon()}
				<Trash2 size={15} aria-hidden="true" />
			{/snippet}
		</Button>
	</div>
</section>

<ConfirmDialog
	{open}
	title="Close your account?"
	consequence="Your account will be closed and your public pages taken down. Reopening requires contacting support."
	match={username}
	confirmLabel="Close my account"
	{working}
	{failure}
	onconfirm={close}
	oncancel={() => {
		open = false;
		failure = undefined;
	}}
/>

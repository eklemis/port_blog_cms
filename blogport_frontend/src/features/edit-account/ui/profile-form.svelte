<script lang="ts">
	import { untrack } from 'svelte';
	import { Button, Field, InlineAlert } from '$lib/shared/ui';
	import { FULL_NAME_MAX, fullNameError } from '$lib/shared/lib/full-name';
	import type { HandlingClass } from '$lib/shared/lib/error-class';
	import { profileChanges, saveProfile, type Profile } from '../api/profile';

	/**
	 * The Profile card — Screen / Account 68:146, J10.
	 *
	 * Username and email are facts, not fields. §04 says so, and so does the
	 * Figma Field component's own description: "read-only facts render as text,
	 * not disabled inputs". The frame draws them as greyed inputs at 55% opacity;
	 * this keeps the box and drops both the input and the opacity, which took
	 * the muted text below 4.5:1.
	 *
	 * Explicit Save, "optimistic, rollback on failure" (Forms Spec): the screen
	 * takes the edit as stored the moment Save is pressed, and puts back what it
	 * believed was stored if the API refuses. The edits themselves always stay.
	 *
	 * Mobile / Account 90:2299 leaves Email out, deliberately: it is a read-only
	 * fact, and everything that can be changed is there at every width (§14).
	 */
	let {
		username,
		email,
		profile,
		fetchFn = undefined,
		onsaved = () => {}
	}: {
		username: string;
		email: string;
		profile: Profile;
		fetchFn?: typeof globalThis.fetch;
		/** The save landed. Whoever else holds this person should ask again. */
		onsaved?: () => void;
	} = $props();

	// Seeds, not bindings — a reloaded page must not throw away typing.
	let saved = $state<Profile>(untrack(() => ({ ...profile })));
	let fullName = $state(untrack(() => profile.full_name));
	let bio = $state(untrack(() => profile.bio ?? ''));

	let nameError = $state<string | undefined>();
	let saving = $state(false);
	let failure = $state<string | undefined>();
	let failureKind = $state<HandlingClass>('notOurs');
	let announced = $state(false);

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (saving) return;

		nameError = fullNameError(fullName);
		if (nameError) return;

		const before = saved;
		const changes = profileChanges(before, { full_name: fullName, bio });

		saving = true;
		failure = undefined;
		announced = false;
		saved = { ...before, ...changes };

		const result = await saveProfile(before, changes, fetchFn);

		saving = false;

		if (!result.ok) {
			saved = before;
			if (result.field === 'full_name') {
				nameError = result.message;
			} else {
				failure = result.message;
				failureKind = result.kind;
			}
			return;
		}

		saved = result.profile;
		announced = true;
		onsaved();
	}
</script>

<form
	novalidate
	onsubmit={save}
	class="flex flex-col gap-4 rounded-xl border border-arch-line bg-arch-surface p-5"
	aria-labelledby="profile-heading"
>
	<h2 id="profile-heading" class="font-mono text-[9px] tracking-[0.9px] text-arch-muted uppercase">
		Profile
	</h2>

	<dl class="grid gap-3 md:grid-cols-2">
		<div class="flex flex-col gap-1.5">
			<dt class="text-[12px] text-arch-muted">Username</dt>
			<dd
				class="rounded-lg border border-arch-line-control bg-arch-surface-2 px-3.5 py-[11px]
				       font-mono text-[13px] text-arch-muted"
			>
				{username}
			</dd>
			<dd class="text-[11px] text-arch-muted">
				Permanent. Your public address is /{username}.
			</dd>
		</div>
		<div class="flex flex-col gap-1.5 max-md:hidden">
			<dt class="text-[12px] text-arch-muted">Email</dt>
			<dd
				class="rounded-lg border border-arch-line-control bg-arch-surface-2 px-3.5 py-[11px]
				       font-mono text-[13px] break-all text-arch-muted"
			>
				{email}
			</dd>
			<dd class="text-[11px] text-arch-muted">Cannot be changed here yet.</dd>
		</div>
	</dl>

	<Field
		label="Full name"
		name="full_name"
		autocomplete="name"
		maxlength={FULL_NAME_MAX}
		bind:value={fullName}
		error={nameError}
		onblur={() => (nameError = fullNameError(fullName))}
	/>

	<div class="flex flex-col gap-1.5">
		<label for="profile-bio" class="text-[12px] text-arch-muted">Bio</label>
		<textarea
			id="profile-bio"
			bind:value={bio}
			rows="2"
			aria-describedby="profile-bio-help"
			class="resize-y rounded-lg border border-arch-line-control bg-arch-surface px-3.5 py-[11px]
			       text-[13px] text-arch-headline"
		></textarea>
		<p id="profile-bio-help" class="text-[11px] text-arch-muted">
			Shown on your public pages beside your name.
		</p>
	</div>

	<InlineAlert message={failure} kind={failureKind} />

	<div
		class="flex items-center justify-between gap-3 border-arch-line max-md:justify-end md:border-t
		       md:pt-4"
	>
		<!-- The phone frame draws Save alone at the end of the row. -->
		<p class="max-w-[300px] text-[11px] text-arch-muted max-md:hidden">
			Untouched fields are never sent — a name-only edit will not wipe your bio.
		</p>
		<Button type="submit" label="Save" loading={saving} />
	</div>

	<!-- One live region for the save, beside the action that causes it. -->
	<p class="sr-only" aria-live="polite">{announced ? 'Profile saved.' : ''}</p>
</form>

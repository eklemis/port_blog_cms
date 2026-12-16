<script lang="ts">
	import { DangerZone, type Holdings } from '$lib/features/close-account';
	import { ProfileForm } from '$lib/features/edit-account';
	import { LanguageChoice } from '$lib/features/choose-language';
	import { ThemeChoice } from '$lib/features/choose-theme';
	import type { Locale } from '$lib/shared/i18n';

	/**
	 * `/studio/account` — Screen / Account 68:146 · Tablet 166:6478 · Mobile
	 * 90:2299. Console Blueprint J10: "The smallest surface and the highest
	 * stakes."
	 *
	 * Three cards, and each is its own kind of write: Profile saves on an
	 * explicit Save, Preferences apply the moment they are chosen, and the
	 * Danger zone asks twice and waits. They are kept apart so no one control
	 * does two of those.
	 *
	 * The h1 is visually hidden under 768px, where the shell's header already
	 * names the screen — one heading at every width.
	 */
	let {
		user,
		holdings,
		locale,
		offered,
		fetchFn = undefined,
		onsaved,
		onclosed,
		onlanguage
	}: {
		user: { username: string; email: string; full_name: string; bio: string | null };
		holdings: Holdings | null;
		locale: Locale;
		offered: readonly Locale[];
		fetchFn?: typeof globalThis.fetch;
		onsaved?: () => void;
		onclosed: () => void;
		onlanguage: (locale: Locale) => void;
	} = $props();

	/** Mobile / Account 90:2299 heads each control in the card's eyebrow style. */
	const LEGEND =
		'text-[12.5px] font-medium text-arch-headline max-md:font-mono max-md:text-[9px] ' +
		'max-md:font-normal max-md:tracking-[0.9px] max-md:text-arch-muted max-md:uppercase';
</script>

<div class="flex flex-col gap-[18px]">
	<h1 class="font-display text-[27px] font-extrabold text-arch-headline max-md:sr-only">Account</h1>

	<div class="grid items-start gap-4 md:grid-cols-2 lg:grid-cols-[minmax(0,520px)_minmax(0,370px)]">
		<ProfileForm
			username={user.username}
			email={user.email}
			profile={{ full_name: user.full_name, bio: user.bio }}
			{fetchFn}
			{onsaved}
		/>

		<div class="flex flex-col gap-4">
			<section
				aria-labelledby="preferences-heading"
				class="flex flex-col gap-[15px] rounded-xl border border-arch-line bg-arch-surface p-5"
			>
				<h2
					id="preferences-heading"
					class="font-mono text-[9px] tracking-[0.9px] text-arch-muted uppercase max-md:sr-only"
				>
					Preferences
				</h2>
				<ThemeChoice legendClass={LEGEND} />
				{#if offered.length > 1}
					<hr class="border-arch-line" />
				{/if}
				<LanguageChoice {locale} {offered} legendClass={LEGEND} onchoose={onlanguage} />
			</section>

			<DangerZone username={user.username} {holdings} {fetchFn} {onclosed} />
		</div>
	</div>
</div>

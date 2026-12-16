<script lang="ts">
	import { Segmented } from '$lib/shared/ui';
	import { en, type Locale } from '$lib/shared/i18n';

	/**
	 * Interface language — Screen / Account 68:146, Preferences.
	 *
	 * The pill's choice with room to breathe: Settings shows both options side
	 * by side rather than behind a menu. Everything else is the pill's —
	 * including the rule that it does not render over a single catalogue, since
	 * a switcher with one option changes a label and nothing else.
	 *
	 * The help line is the frame's, and it carries §02's distinction: this is
	 * the language of the interface, never of a document someone writes.
	 */
	let {
		locale,
		offered,
		legendClass,
		onchoose
	}: {
		locale: Locale;
		/** What the product can actually speak — from `availableLocales()`. */
		offered: readonly Locale[];
		legendClass?: string;
		onchoose: (locale: Locale) => void;
	} = $props();

	// Language names are never translated — see the pill.
	const options = $derived(
		offered.map((option) => ({ value: option, label: en.language[option] }))
	);
</script>

{#if offered.length > 1}
	<Segmented
		legend="Interface language"
		{options}
		value={locale}
		{legendClass}
		help="Separate from the language a CV or cover letter is written in — that is set per document."
		onchange={(next) => {
			if (next !== locale) onchoose(next);
		}}
	/>
{/if}

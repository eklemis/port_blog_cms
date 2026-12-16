<script lang="ts">
	import { Menu } from '$lib/shared/ui';
	import { LOCALES, en } from '$lib/shared/i18n';

	/**
	 * "Written in English ▾" — Screen / CV builder 69:2, Career Studio §02.
	 *
	 * The second of the two settings behind "language selection": the document's
	 * language, not the reader's. So it offers every language a document may be
	 * written in, not `availableLocales()` — someone can write an Indonesian
	 * résumé in a product whose buttons are still only English.
	 *
	 * "Does not retranslate." Choosing one relabels the document and nothing in
	 * it changes, which is why it waits for Save like every other field.
	 */
	let { language, onchoose }: { language: string; onchoose: (language: string) => void } = $props();

	const names: Record<string, string> = { en: en.language.en, id: en.language.id };

	// The API takes any short code. One with no name here is shown as the code
	// rather than passed off as a language it is not.
	const name = $derived(names[language] ?? language.toUpperCase());
</script>

<Menu label="Written in {name}" startOnPhone>
	{#snippet trigger()}
		<span class="flex items-center gap-[5px] text-[10.5px] text-arch-muted">
			Written in <span class="font-semibold text-arch-headline">{name}</span>
			<span aria-hidden="true" class="text-[9px]">▾</span>
		</span>
	{/snippet}
	{#snippet items(close)}
		{#each LOCALES as option (option)}
			<button
				type="button"
				role="menuitem"
				aria-current={option === language ? 'true' : undefined}
				onclick={() => {
					close();
					if (option !== language) onchoose(option);
				}}
				class="px-4 py-2 text-left text-[13px] text-arch-headline hover:bg-arch-surface-2
				       aria-[current]:font-semibold aria-[current]:text-arch-accent-ink"
			>
				{names[option]}
			</button>
		{/each}
	{/snippet}
</Menu>

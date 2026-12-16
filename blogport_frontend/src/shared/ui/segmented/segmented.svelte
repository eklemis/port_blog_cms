<script lang="ts" generics="T extends string">
	/**
	 * Segmented — one choice out of a few, all of them visible.
	 *
	 * Screen / Account 68:146 draws it for Theme and Interface language: a
	 * surface-2 track, the chosen option raised onto the surface with a hairline
	 * border. Underneath it is a native radio group, so arrow keys, focus and the
	 * "checked" state are the platform's rather than a reimplementation of them.
	 * The inputs are visually hidden; the label is what is drawn, so it wears
	 * the app's one focus ring (app.css) when its input has keyboard focus.
	 *
	 * A choice here applies at once — the Forms Spec's "applies instantly, no
	 * save button" — so the caller acts in `onchange`.
	 */
	let {
		legend,
		options,
		value,
		help,
		legendClass = 'text-[12.5px] font-medium text-arch-headline',
		onchange
	}: {
		legend: string;
		options: readonly { value: T; label: string }[];
		value: T;
		/** Said under the track and read out as the group's description. */
		help?: string;
		/** The label's look varies by width in the frames; its role does not. */
		legendClass?: string;
		onchange: (value: T) => void;
	} = $props();

	const id = $props.id();

	// Local, so a choice shows at once even while the caller's work runs.
	let chosen = $derived(value);
</script>

<div
	role="radiogroup"
	aria-labelledby="{id}-legend"
	aria-describedby={help ? `${id}-help` : undefined}
	class="flex flex-col gap-[7px]"
>
	<span id="{id}-legend" class={legendClass}>{legend}</span>

	<div class="flex rounded-[9px] bg-arch-surface-2 p-[3px]">
		{#each options as option (option.value)}
			<label
				class="flex min-h-[30px] flex-1 cursor-pointer items-center justify-center rounded-[7px]
				       border px-2 text-center text-[12px]
				       has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2
				       has-[:focus-visible]:outline-arch-accent-ink
				       {chosen === option.value
					? 'border-arch-line bg-arch-surface font-semibold text-arch-headline'
					: 'border-transparent text-arch-muted'}"
			>
				<input
					type="radio"
					name={id}
					value={option.value}
					checked={chosen === option.value}
					onchange={() => {
						chosen = option.value;
						onchange(option.value);
					}}
					class="sr-only"
				/>
				{option.label}
			</label>
		{/each}
	</div>

	{#if help}
		<p id="{id}-help" class="text-[10.5px] text-arch-muted">{help}</p>
	{/if}
</div>

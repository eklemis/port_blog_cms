<script lang="ts">
	import { onMount } from 'svelte';
	import { Segmented } from '$lib/shared/ui';
	import { applyTheme, readTheme, type Theme } from '../model/theme';

	/**
	 * Theme — Screen / Account 68:146, Preferences. Applies at once; there is no
	 * Save, and no server call (Forms Spec, Account & settings).
	 *
	 * The stored choice is read on mount because storage exists only in the
	 * browser. Server-rendered, the control says System — the default, and what
	 * most people have — until it knows better.
	 */
	let { legendClass }: { legendClass?: string } = $props();

	let theme = $state<Theme>('system');

	onMount(() => {
		theme = readTheme();
	});

	const OPTIONS = [
		{ value: 'light', label: 'Light' },
		{ value: 'dark', label: 'Dark' },
		{ value: 'system', label: 'System' }
	] as const;
</script>

<Segmented
	legend="Theme"
	options={OPTIONS}
	value={theme}
	{legendClass}
	help="Three states, not two — System follows your OS and is the default."
	onchange={(next) => {
		theme = next;
		applyTheme(next);
	}}
/>

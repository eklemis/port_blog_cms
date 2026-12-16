<script lang="ts">
	import { goto, invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { chooseLocale } from '$lib/features/choose-language';
	import { AccountPage } from '$lib/pages/account';
	import { ACCOUNT_CLOSED_ROUTE } from '$lib/shared/config/routes';
	import type { Locale } from '$lib/shared/i18n';
	import type { PageProps } from './$types';

	/** `/studio/account` — Console Blueprint §03, J10. */
	let { data }: PageProps = $props();

	/**
	 * The console layout holds this same person, and its loader does not re-run
	 * on a client-side navigation — so without this, leaving the screen and
	 * coming back showed the name from before the save.
	 */
	const onsaved = () => invalidateAll();

	/**
	 * "Exit completely". The proxy has already cleared the cookies; the
	 * invalidation makes the next load see that rather than the session this
	 * page was rendered with.
	 */
	const onclosed = () =>
		// eslint-disable-next-line svelte/no-navigation-without-resolve
		goto(ACCOUNT_CLOSED_ROUTE, { replaceState: true, invalidateAll: true });

	/**
	 * Every page here is server-rendered in the language of the request, so a
	 * new language is a reload rather than a string swap — see `chooseLocale`.
	 */
	async function onlanguage(locale: Locale) {
		if (await chooseLocale(locale)) location.reload();
	}
</script>

<svelte:head>
	<title>Account</title>
</svelte:head>

{#if page.data.user}
	<AccountPage
		user={page.data.user}
		holdings={data.holdings}
		locale={data.locale}
		offered={data.offered}
		{onsaved}
		{onclosed}
		{onlanguage}
	/>
{/if}

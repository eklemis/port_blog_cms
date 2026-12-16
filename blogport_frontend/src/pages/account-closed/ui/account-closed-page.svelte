<script lang="ts">
	import { resolve } from '$app/paths';
	import { PRODUCT_NAME } from '$lib/shared/config/product';

	/**
	 * `/account/closed` — the plain confirmation page J10 ends on, and where J2
	 * sends `USER_DELETED`: "Clear everything and route to /account/closed — do
	 * not loop through login."
	 *
	 * No frame draws it. §07 gives the copy — "That account has been closed. If
	 * this is a mistake, contact support." — and this page is that sentence and
	 * nothing more: no sign-in link, because signing in to a closed account is
	 * a 403 and the loop J2 forbids.
	 */
</script>

<div class="flex min-h-screen flex-col bg-arch-bg">
	<header class="flex h-[60px] shrink-0 items-center px-5 py-4 md:h-auto md:px-[30px] md:py-[22px]">
		<a
			href={resolve('/')}
			class="font-display text-[18px] font-extrabold tracking-tight text-arch-headline
			       md:text-[19px]"
		>
			{PRODUCT_NAME}
		</a>
	</header>

	<main
		id="main"
		class="flex flex-1 flex-col px-5 pb-12 md:items-center md:justify-center md:px-6 md:py-10"
	>
		<div
			class="flex w-full flex-col gap-3 md:max-w-[520px] md:rounded-[14px] md:border
			       md:border-arch-line md:bg-arch-surface md:p-10"
		>
			<h1
				class="font-display text-[28px] leading-[34px] font-extrabold tracking-tight
				       text-arch-headline md:text-[26px] md:leading-tight"
			>
				That account has been closed.
			</h1>
			<p class="text-[14px] text-arch-muted">If this is a mistake, contact support.</p>
		</div>
	</main>
</div>

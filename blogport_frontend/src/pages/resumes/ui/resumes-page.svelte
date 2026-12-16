<script lang="ts">
	import { untrack } from 'svelte';
	import { Plus, Search } from '@lucide/svelte';
	import { Button, EmptyState, InlineAlert } from '$lib/shared/ui';
	import { CONSOLE_ROUTES } from '$lib/shared/config/routes';
	import { relativeDate } from '$lib/shared/lib/relative-time';
	import { sectionsLine } from '$lib/entities/cv';
	import { createCv } from '$lib/features/create-cv';
	import type { HandlingClass } from '$lib/shared/lib/error-class';
	import { Pager } from '$lib/widgets/pager';
	import { useHeaderAction } from '$lib/widgets/studio-shell';

	/**
	 * `/studio/resumes` — Screen / Résumés 241:5528.
	 *
	 * Four columns: Résumé, Summary, Sections, Updated. Tablet 241:5800 drops
	 * Summary, and Mobile 243:5720 moves the date onto the counts line. Search
	 * and a sort, and no topic filter — §02: "no topic filter, because a CV
	 * carries no topics."
	 *
	 * **Updated, never "Edited"** — §09. A database trigger stamps it on every
	 * write, so archiving and restoring move it too, and "Edited" would claim
	 * something about authorship the value does not carry.
	 */
	type Row = {
		id: string;
		role: string;
		bio: string;
		experiences: unknown[];
		highlighted_projects: unknown[];
		updated_at: string;
	};

	let {
		resumes,
		total,
		everything = null,
		page,
		perPage,
		filtered,
		failed = false,
		search = '',
		sort = null,
		displayName,
		onquery,
		oncreated,
		fetchFn = undefined
	}: {
		resumes: Row[];
		total: number;
		/** Every résumé, unfiltered — for the sentence a filtered-empty list needs. */
		everything?: number | null;
		page: number;
		perPage: number;
		filtered: boolean;
		failed?: boolean;
		search?: string;
		sort?: string | null;
		/** The name a new document is born with. The only field known before the builder. */
		displayName: string;
		/** Every change writes to the URL; the caller decides how. */
		onquery: (changes: Record<string, string | null>) => void;
		/** A new résumé exists at this id, and the builder is where it gets written. */
		oncreated: (id: string) => void;
		fetchFn?: typeof globalThis.fetch;
	} = $props();

	// A seed, not a binding: the field is the person's from the moment it
	// renders, and a loader that re-ran would otherwise overwrite their typing.
	let typed = $state(untrack(() => search));
	let timer: ReturnType<typeof setTimeout> | undefined;

	let creating = $state(false);
	let failure = $state<string | undefined>();
	let failureKind = $state<HandlingClass>('notOurs');

	/** 300ms, the posts list's figure. The two should not feel different. */
	function searched(value: string) {
		typed = value;
		clearTimeout(timer);
		timer = setTimeout(() => onquery({ search: value || null, page: null }), 300);
	}

	async function add() {
		if (creating) return;

		creating = true;
		failure = undefined;

		const result = await createCv(displayName, fetchFn);

		creating = false;

		if (!result.ok) {
			failure = result.message;
			failureKind = result.kind;
			return;
		}

		oncreated(result.id);
	}

	// Mobile / Résumés 243:5720 puts the action in the shell's header.
	useHeaderAction({
		run: add,
		get loading() {
			return creating;
		}
	});

	/**
	 * A row is named by its role, and a row with no role yet is not a blank cell.
	 *
	 * The document is born empty — J6 names it in the builder — so this is the
	 * one moment that state is visible, and a row nobody can click is the one
	 * thing it must not become.
	 */
	const title = (row: Row) => row.role.trim() || 'Untitled résumé';

	/**
	 * Fixed widths for the two short columns, so the name and the summary split
	 * what is left and a long bio cannot push the date off the row.
	 */
	const COLUMNS = [
		{ label: 'Résumé', class: '' },
		{ label: 'Summary', class: 'hidden lg:table-cell' },
		{ label: 'Sections', class: 'w-[180px]' },
		{ label: 'Updated', class: 'w-[150px]' }
	];
</script>

<!-- eslint-disable svelte/no-navigation-without-resolve --
	Row hrefs are built from ids that arrive at runtime. -->

<div class="flex flex-col gap-4">
	<!-- On a phone the shell's header names the screen and carries New, so the
	     title is kept for screen readers and the button is removed, not hidden. -->
	<div class="flex items-center justify-between gap-4 max-md:contents">
		<h1 class="font-display text-[19px] font-bold text-arch-headline max-md:sr-only">Résumés</h1>
		<div class="max-md:hidden">
			<Button label="New résumé" loading={creating} onclick={add}>
				{#snippet icon()}<Plus size={15} aria-hidden="true" />{/snippet}
			</Button>
		</div>
	</div>

	<!-- 241:5528 draws this above the controls. J6's reason for the plural, in
	     the place someone first meets it. -->
	<p class="rounded-lg bg-arch-surface px-4 py-3 text-[11.5px] text-arch-muted">
		Several résumés is the point — one tailored per audience. Name each by the role it is for.
	</p>

	<InlineAlert message={failure} kind={failureKind} />

	<div class="flex flex-wrap items-center gap-2.5">
		<label class="relative flex items-center">
			<Search size={14} class="absolute left-3 text-arch-muted" aria-hidden="true" />
			<input
				type="search"
				value={typed}
				aria-label="Search résumés"
				placeholder="Search résumés…"
				oninput={(event) => searched(event.currentTarget.value)}
				class="h-[34px] w-[240px] rounded-[7px] border border-arch-line-control bg-arch-surface
				       pr-3 pl-9 text-[12.5px] text-arch-headline placeholder:text-arch-muted"
			/>
		</label>

		<select
			aria-label="Sort"
			value={sort ?? 'updated_newest'}
			onchange={(event) => onquery({ sort: event.currentTarget.value, page: null })}
			class="h-[34px] rounded-[7px] border-0 bg-transparent px-1 text-[12.5px] text-arch-muted"
		>
			<option value="updated_newest">Recently updated</option>
			<option value="newest">Newest</option>
			<option value="oldest">Oldest</option>
		</select>
	</div>

	{#if failed}
		<InlineAlert
			message="That list didn’t load. Nothing you’ve written is affected."
			kind="notOurs"
		/>
	{:else if resumes.length}
		<!-- One table, reshaped rather than duplicated. Mobile / Résumés 243:5720
		     draws cards — role, a counts pill, then the summary — and a second
		     hidden copy of every row would be a second copy of every link. Below
		     `md` the table elements become blocks, which drops the grid
		     semantics along with the column headers; at that width the headers
		     are not drawn either, and each cell carries its own meaning. -->
		<div class="md:rounded-xl md:border md:border-arch-line md:bg-arch-surface">
			<table class="block w-full border-collapse text-left md:table md:table-fixed">
				<thead class="hidden md:table-header-group">
					<tr class="border-b border-arch-line">
						{#each COLUMNS as column (column.label)}
							<th
								scope="col"
								class="px-5 py-3 font-mono text-[9px] font-normal tracking-[0.9px]
								       text-arch-muted uppercase {column.class}"
							>
								{column.label}
							</th>
						{/each}
					</tr>
				</thead>
				<tbody class="flex flex-col gap-2.5 md:table-row-group">
					{#each resumes as resume (resume.id)}
						<tr
							class="flex flex-col gap-2 rounded-xl border border-arch-line bg-arch-surface p-4
							       md:table-row md:rounded-none md:border-0 md:border-b md:bg-transparent md:p-0 md:last:border-0"
						>
							<td class="md:px-5 md:py-3.5 md:text-[13px]">
								<a
									href="{CONSOLE_ROUTES.resumes}/{encodeURIComponent(resume.id)}"
									class="text-[15px] font-bold text-arch-headline hover:text-arch-accent-ink
									       md:text-[13px] md:font-medium"
								>
									{title(resume)}
								</a>
							</td>
							<!-- One line in the table: a row that grows with its longest
							     bio stops being a table. Tablet drops it, and a card has
							     room to read it whole. -->
							<td
								class="order-last text-[12.5px] leading-[19px] text-arch-headline
								       md:hidden lg:table-cell lg:truncate lg:px-5 lg:py-3.5 lg:text-[12px]"
							>
								{resume.bio}
							</td>
							<td class="md:px-5 md:py-3.5 md:text-[11.5px] md:whitespace-nowrap">
								<!-- A pill on the card, plain text in the column: on a card
								     it is the only thing between two runs of prose. The date
								     joins it there, having no column of its own. -->
								<span
									class="inline-block rounded-full bg-arch-surface-2 px-2.5 py-[5px] text-[11px]
									       leading-[1.2] text-arch-muted
									       md:inline md:bg-transparent md:p-0 md:text-[11.5px]"
								>
									{sectionsLine(resume)}<span class="md:hidden"
										>{` · ${relativeDate(resume.updated_at)}`}</span
									>
								</span>
							</td>
							<td
								class="hidden text-[11.5px] text-arch-muted md:table-cell md:px-5 md:py-3.5
								       md:whitespace-nowrap"
							>
								{relativeDate(resume.updated_at)}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>

		<Pager
			shown={resumes.length}
			{total}
			{page}
			{perPage}
			noun="résumés"
			onpage={(next) => onquery({ page: String(next) })}
		/>
	{:else if filtered}
		<EmptyState
			title="No résumés match that."
			message={everything
				? `You have ${everything} ${everything === 1 ? 'résumé' : 'résumés'}; none of them match this search.`
				: 'Nothing here matches this search.'}
		>
			{#snippet action()}
				<Button
					kind="secondary"
					label="Clear search"
					onclick={() => {
						typed = '';
						onquery({ search: null, page: null });
					}}
				/>
			{/snippet}
		</EmptyState>
	{:else}
		<!-- No second "New résumé" here: the header's is on screen, and two
		     buttons with one name are two things to tell apart by position. -->
		<EmptyState
			title="No résumés yet."
			message="A résumé here is one version of you, written for one audience. Most people end up with several."
		/>
	{/if}
</div>

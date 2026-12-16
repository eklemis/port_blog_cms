import type { PageServerLoad } from './$types';
import { authenticatedFetch } from '$lib/shared/api/backend.server';
import { availableLocales } from '$lib/shared/i18n';

/**
 * `/studio/account` — Screen / Account 68:146, J10.
 *
 * The profile is not fetched here. hooks.server.ts rebuilds `locals.user` from
 * `GET /api/users/me` on every request and the console layout hands it down,
 * so a second call would ask the same question twice in one request.
 *
 * What this adds is the Danger zone's counts — J10: "List what goes dark, with
 * counts". Three paged listings at `per_page=1`, read for their `total`, in
 * parallel, the way the Overview reads its tiles. All three or none: a
 * sentence with one number missing would have to invent a zero for it, and a
 * zero is the one number that says there is nothing to lose.
 */

async function total(event: Parameters<PageServerLoad>[0], path: string): Promise<number | null> {
	try {
		const response = await authenticatedFetch(event, path);
		if (!response.ok) return null;

		const body = (await response.json()) as { data?: { total?: unknown } };
		const value = body.data?.total;
		return typeof value === 'number' ? value : null;
	} catch {
		return null;
	}
}

export const load: PageServerLoad = async (event) => {
	const [posts, projects, resumes] = await Promise.all([
		total(event, '/api/blog?per_page=1'),
		total(event, '/api/projects?per_page=1'),
		total(event, '/api/cvs?per_page=1')
	]);

	const holdings =
		posts === null || projects === null || resumes === null ? null : { posts, projects, resumes };

	return { holdings, locale: event.locals.locale, offered: availableLocales() };
};

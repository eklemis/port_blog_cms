import { beforeEach, expect, test, vi } from 'vitest';

const fetchImpl = vi.fn();

let unreachable: Error | null = null;

vi.mock('$lib/shared/api/backend.server', () => ({
	authenticatedFetch: async (...args: unknown[]) => {
		if (unreachable) throw unreachable;
		return fetchImpl(...args);
	}
}));

const { load } = await import('./+page.server');

/**
 * `/studio/account` — what the Danger zone counts. J10: "List what goes dark,
 * with counts". Three paged listings, each asked for one row and its `total`.
 * The profile itself is not fetched here: the console layout already holds a
 * fresh `GET /api/users/me` for this request.
 */

function backend(totals: Record<string, number | 'refused'>) {
	fetchImpl.mockImplementation(async (_event: unknown, path: string) => {
		const key = Object.keys(totals).find((candidate) => String(path).startsWith(candidate));
		if (!key) throw new Error(`unexpected path ${path}`);
		const total = totals[key];
		if (total === 'refused') return { ok: false, json: async () => ({}) };
		return { ok: true, json: async () => ({ data: { items: [], total } }) };
	});
}

const event = () => ({ locals: { locale: 'en' } });

beforeEach(() => {
	unreachable = null;
	fetchImpl.mockReset();
});

test('counts posts, projects and résumés from each listing’s total', async () => {
	backend({ '/api/blog': 24, '/api/projects': 8, '/api/cvs': 3 });

	const data = await load(event() as never);

	expect(data).toMatchObject({ holdings: { posts: 24, projects: 8, resumes: 3 } });
	const paths = fetchImpl.mock.calls.map(([, path]) => path).sort();
	expect(paths).toEqual([
		'/api/blog?per_page=1',
		'/api/cvs?per_page=1',
		'/api/projects?per_page=1'
	]);
});

test('one count missing means no counts — never a zero standing in for one', async () => {
	backend({ '/api/blog': 24, '/api/projects': 'refused', '/api/cvs': 3 });

	const data = await load(event() as never);

	expect(data).toMatchObject({ holdings: null });
});

test('an unreachable API still renders the screen', async () => {
	unreachable = new Error('ECONNREFUSED');

	const data = await load(event() as never);

	expect(data).toMatchObject({ holdings: null });
});

test('offers only the languages this build can speak', async () => {
	backend({ '/api/blog': 0, '/api/projects': 0, '/api/cvs': 0 });

	const data = await load(event() as never);

	expect(data).toMatchObject({ locale: 'en', offered: ['en'] });
});

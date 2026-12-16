import { expect, test, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { expectNoA11yViolations } from '$lib/shared/test/a11y';
import CvBuilderPage from './cv-builder-page.svelte';

/** `/studio/resumes/[id]` — Screen / CV builder 69:2. */

/** These specs render without the stylesheet, so hit areas are not real. */
const UNSTYLED_GEOMETRY = { rules: { 'target-size': { enabled: false } } };

const CV = {
	id: 'cv-1',
	language: 'en',
	role: 'Senior Backend Engineer',
	display_name: 'Jane Doe',
	experiences: [
		{
			company: 'Tokopedia',
			position: 'Backend Engineer',
			location: 'Jakarta',
			start_date: '2022-01',
			end_date: '2025-04',
			tasks: ['Built the order-events pipeline'],
			achievements: ['Reduced latency by 40%'],
			description: 'Led the platform team.'
		}
	],
	core_skills: [
		{ title: 'Backend', description: 'Rust, Postgres' },
		{ title: 'Infra', description: 'GCP, Terraform' },
		{ title: 'Data', description: 'Kafka' }
	],
	educations: [{ institution: 'ITB', degree: 'BSc Informatics', graduation_year: 2019 }],
	highlighted_projects: [
		{
			id: 'p-1',
			slug: 'blogport-cms',
			title: 'Blogport CMS',
			short_description: 'A portfolio CMS.'
		}
	],
	contact_info: [
		{ contact_type: 'phone_number' as const, title: 'Mobile', content: '+62…' },
		{ contact_type: 'web_page' as const, title: 'Site', content: 'https://example.test' },
		{ contact_type: 'web_page' as const, title: 'GitHub', content: 'https://github.test' }
	]
};

const json = (body: unknown, status = 200) => Response.json(body, { status });

const props = (over: Record<string, unknown> = {}) => ({
	cv: CV,
	fetchFn: vi.fn(async () => json({ data: { id: 'cv-1' } })) as unknown as typeof fetch,
	...over
});

const sent = (mock: { mock: { calls: unknown[] } }) =>
	mock.mock.calls as unknown as [string, RequestInit][];

test('the document is titled by the role it is for', async () => {
	const screen = render(CvBuilderPage, props());

	await expect
		.element(screen.getByRole('heading', { level: 1, name: 'Senior Backend Engineer' }))
		.toBeInTheDocument();
});

test('a résumé with no role yet is still findable on screen', async () => {
	const screen = render(CvBuilderPage, props({ cv: { ...CV, role: '' } }));

	await expect
		.element(screen.getByRole('heading', { level: 1, name: 'Untitled résumé' }))
		.toBeInTheDocument();
});

test('identity opens with what is on the document', async () => {
	const screen = render(CvBuilderPage, props());

	await expect
		.element(screen.getByRole('textbox', { name: 'Role' }))
		.toHaveValue('Senior Backend Engineer');
	await expect
		.element(screen.getByRole('textbox', { name: 'Display name' }))
		.toHaveValue('Jane Doe');
});

test('the rail carries all four collections', async () => {
	// All four list their rows now. Highlighted projects is the one that picks
	// rather than types, because its identity belongs to the project.
	const screen = render(CvBuilderPage, props());

	await expect
		.element(screen.getByRole('region', { name: 'Core skills' }).getByText('Backend'))
		.toBeInTheDocument();
	await expect
		.element(screen.getByRole('region', { name: 'Education' }).getByText('ITB'))
		.toBeInTheDocument();
	await expect
		.element(screen.getByRole('region', { name: 'Contact details' }).getByText('Mobile'))
		.toBeInTheDocument();
	await expect
		.element(screen.getByRole('region', { name: 'Highlighted projects' }).getByText('Blogport CMS'))
		.toBeInTheDocument();
});

test('saving sends identity and the whole experience list', async () => {
	// `experiences` is a ReplaceOp — there is no per-item patch.
	const fetchFn = vi.fn(async () => json({ data: { id: 'cv-1' } }));
	const screen = render(CvBuilderPage, props({ fetchFn: fetchFn as unknown as typeof fetch }));

	await screen.getByRole('textbox', { name: 'Role' }).fill('Staff Engineer');
	await screen.getByRole('button', { name: 'Save' }).click();

	await vi.waitFor(() => expect(fetchFn).toHaveBeenCalled());
	const [url, init] = sent(fetchFn)[0];
	expect(url).toBe('/api/cvs/cv-1');
	const body = JSON.parse(String(init.body));
	expect(body.role).toBe('Staff Engineer');
	expect(body.experiences.replace).toHaveLength(1);
});

test('a save carries through the fields this form never drew', async () => {
	const fetchFn = vi.fn(async () => json({ data: { id: 'cv-1' } }));
	const screen = render(CvBuilderPage, props({ fetchFn: fetchFn as unknown as typeof fetch }));

	await screen.getByRole('button', { name: 'Save' }).click();

	await vi.waitFor(() => expect(fetchFn).toHaveBeenCalled());
	const [first] = JSON.parse(String(sent(fetchFn)[0][1].body)).experiences.replace;
	expect(first.achievements).toEqual(['Reduced latency by 40%']);
	expect(first.description).toBe('Led the platform team.');
});

test('a failed save keeps every edit', async () => {
	const fetchFn = vi.fn(async () => json({ error: { code: 'INTERNAL_ERROR' } }, 500));
	const screen = render(CvBuilderPage, props({ fetchFn: fetchFn as unknown as typeof fetch }));

	await screen.getByRole('textbox', { name: 'Role' }).fill('Staff Engineer');
	await screen.getByRole('button', { name: 'Save' }).click();

	await expect.element(screen.getByRole('status')).toBeInTheDocument();
	await expect.element(screen.getByRole('textbox', { name: 'Role' })).toHaveValue('Staff Engineer');
});

test('a changed language is saved with the document', async () => {
	const fetchFn = vi.fn(async () => json({ data: { id: 'cv-1' } }));
	const screen = render(CvBuilderPage, props({ fetchFn }));

	await screen.getByRole('button', { name: 'Written in English' }).click();
	await screen.getByRole('menuitem', { name: 'Bahasa Indonesia' }).click();
	expect(fetchFn).not.toHaveBeenCalled();

	await screen.getByRole('button', { name: 'Save' }).click();

	await vi.waitFor(() => expect(fetchFn).toHaveBeenCalledOnce());
	expect(JSON.parse(String(sent(fetchFn)[0][1].body)).language).toBe('id');
});

test('an untouched language is not sent', async () => {
	// Absent keeps the CV's own language, so a save cannot relabel a document.
	const fetchFn = vi.fn(async () => json({ data: { id: 'cv-1' } }));
	const screen = render(CvBuilderPage, props({ fetchFn }));

	await screen.getByRole('button', { name: 'Save' }).click();

	await vi.waitFor(() => expect(fetchFn).toHaveBeenCalledOnce());
	expect(JSON.parse(String(sent(fetchFn)[0][1].body))).not.toHaveProperty('language');
});

test('the title is announced in the language it is written in', async () => {
	// Accessibility Spec §12, WCAG 3.1.2.
	const screen = render(CvBuilderPage, props({ cv: { ...CV, language: 'id' } }));

	await expect.element(screen.getByRole('heading', { level: 1 })).toHaveAttribute('lang', 'id');
});

test('our own words for an unnamed résumé stay in the interface’s language', async () => {
	const screen = render(CvBuilderPage, props({ cv: { ...CV, role: '', language: 'id' } }));

	await expect.element(screen.getByRole('heading', { level: 1 })).not.toHaveAttribute('lang');
});

test('an email address can be a contact detail', async () => {
	const screen = render(
		CvBuilderPage,
		props({
			cv: {
				...CV,
				contact_info: [{ contact_type: 'email' as const, title: '', content: 'jane@example.test' }]
			}
		})
	);

	// Summarised by its kind when nobody has titled it.
	const row = screen.getByRole('button', { name: 'Edit Email' });
	await row.click();

	const kind = screen.getByRole('combobox', { name: 'Kind' });
	await expect.element(kind).toHaveValue('email');
	expect([...(kind.element() as HTMLSelectElement).options].map((o) => o.text)).toEqual([
		'Email',
		'Phone',
		'Web page'
	]);
});

test('a résumé that is not yours is refused in plain words', async () => {
	const screen = render(CvBuilderPage, props({ cv: null, denied: true }));

	await expect.element(screen.getByText('We couldn’t find that résumé.')).toBeInTheDocument();
	await expect
		.element(screen.getByRole('link', { name: 'Back to résumés' }))
		.toHaveAttribute('href', '/studio/resumes');
});

test('has no accessibility violations', async () => {
	render(CvBuilderPage, props());

	await expectNoA11yViolations(document.body, UNSTYLED_GEOMETRY);
});

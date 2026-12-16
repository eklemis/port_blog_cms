import type { ComponentProps } from 'svelte';
import { expect, test, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { expectNoA11yViolations } from '$lib/shared/test/a11y';
import AccountPage from './account-page.svelte';

/**
 * `/studio/account` — Screen / Account 68:146, J10. The last console section:
 * Profile, Preferences, and the Danger zone.
 */

const UNSTYLED_GEOMETRY = { rules: { 'target-size': { enabled: false } } };

type Props = ComponentProps<typeof AccountPage>;

const props = (over: Partial<Props> = {}): Props => ({
	user: {
		username: 'janedoe',
		email: 'jane@example.com',
		full_name: 'Jane Doe',
		bio: 'Backend engineer, mostly Rust.'
	},
	holdings: { posts: 24, projects: 8, resumes: 3 },
	locale: 'en',
	offered: ['en'],
	fetchFn: vi.fn(async () => Response.json({ data: {} })) as unknown as typeof fetch,
	onclosed: () => {},
	onlanguage: () => {},
	...over
});

test('is one screen named Account', async () => {
	const screen = render(AccountPage, props());

	await expect
		.element(screen.getByRole('heading', { level: 1, name: 'Account' }))
		.toBeInTheDocument();
});

test('carries the three cards the frame draws', async () => {
	const screen = render(AccountPage, props());

	await expect.element(screen.getByRole('form', { name: 'Profile' })).toBeInTheDocument();
	await expect.element(screen.getByRole('region', { name: 'Preferences' })).toBeInTheDocument();
	await expect.element(screen.getByRole('region', { name: 'Danger zone' })).toBeInTheDocument();
});

test('theme is always offered; language only when there is a second one', async () => {
	const one = render(AccountPage, props());

	await expect.element(one.getByRole('radiogroup', { name: 'Theme' })).toBeInTheDocument();
	expect(one.getByRole('radiogroup', { name: 'Interface language' }).elements()).toHaveLength(0);
	one.unmount();

	const two = render(AccountPage, props({ offered: ['en', 'id'] }));
	await expect
		.element(two.getByRole('radiogroup', { name: 'Interface language' }))
		.toBeInTheDocument();
});

test('a language choice is handed up to the route', async () => {
	const onlanguage = vi.fn();
	const screen = render(AccountPage, props({ offered: ['en', 'id'], onlanguage }));

	await screen.getByRole('radio', { name: 'Bahasa Indonesia' }).click();

	expect(onlanguage).toHaveBeenCalledWith('id');
});

test('the Danger zone counts what the account holds', async () => {
	const screen = render(AccountPage, props());

	await expect
		.element(screen.getByText(/takes down 24 posts, 8 projects and 3 résumés/))
		.toBeInTheDocument();
});

test('has no WCAG 2.2 AA violations', async () => {
	const screen = render(AccountPage, props({ offered: ['en', 'id'] }));

	await expectNoA11yViolations(screen.container, UNSTYLED_GEOMETRY);
});

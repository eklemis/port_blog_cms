import { expect, test, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { userEvent } from '@vitest/browser/context';
import { expectNoA11yViolations } from '$lib/shared/test/a11y';
import ProfileForm from './profile-form.svelte';

/** Screen / Account 68:146 — the Profile card. J10. */

/** These specs render without the stylesheet, so hit areas are not real. */
const UNSTYLED_GEOMETRY = { rules: { 'target-size': { enabled: false } } };

const props = (over: Record<string, unknown> = {}) => ({
	username: 'janedoe',
	email: 'jane@example.com',
	profile: { full_name: 'Jane Doe', bio: 'Backend engineer, mostly Rust.' },
	fetchFn: vi.fn(async () =>
		Response.json({ data: { full_name: 'Jane Doe', bio: 'Backend engineer, mostly Rust.' } })
	) as unknown as typeof fetch,
	...over
});

const sent = (mock: unknown) =>
	(mock as { mock: { calls: [string, RequestInit][] } }).mock.calls.map(([, init]) =>
		JSON.parse(String(init.body))
	);

test('username and email are facts, not fields', async () => {
	// §04: "Render email and username as read-only facts, not disabled inputs."
	// The frame draws them greyed; the component description on its own Field
	// says the same as §04 — read-only facts render as text.
	const screen = render(ProfileForm, props());

	await expect.element(screen.getByText('janedoe', { exact: true })).toBeInTheDocument();
	await expect.element(screen.getByText('jane@example.com')).toBeInTheDocument();
	expect(screen.getByRole('textbox', { name: 'Username' }).elements()).toHaveLength(0);
	expect(screen.getByRole('textbox', { name: 'Email' }).elements()).toHaveLength(0);
});

test('says out loud that the public address never changes', async () => {
	// §02: "a genuine promise worth making out loud on the account screen".
	const screen = render(ProfileForm, props());

	await expect
		.element(screen.getByText('Permanent. Your public address is /janedoe.'))
		.toBeInTheDocument();
	await expect.element(screen.getByText('Cannot be changed here yet.')).toBeInTheDocument();
});

test('opens with the name and bio on the account', async () => {
	const screen = render(ProfileForm, props());

	await expect.element(screen.getByRole('textbox', { name: 'Full name' })).toHaveValue('Jane Doe');
	await expect
		.element(screen.getByRole('textbox', { name: 'Bio' }))
		.toHaveValue('Backend engineer, mostly Rust.');
});

test('a name-only edit does not send the bio', async () => {
	const fetchFn = props().fetchFn;
	const screen = render(ProfileForm, props({ fetchFn }));

	await screen.getByRole('textbox', { name: 'Full name' }).fill('Jane Q. Doe');
	await screen.getByRole('button', { name: 'Save' }).click();

	await vi.waitFor(() => expect(sent(fetchFn)).toEqual([{ full_name: 'Jane Q. Doe' }]));
});

test('an emptied bio is cleared', async () => {
	const fetchFn = props().fetchFn;
	const screen = render(ProfileForm, props({ fetchFn }));

	await screen.getByRole('textbox', { name: 'Bio' }).fill('');
	await screen.getByRole('button', { name: 'Save' }).click();

	await vi.waitFor(() => expect(sent(fetchFn)).toEqual([{ full_name: 'Jane Doe', bio: null }]));
});

test('a saved profile is announced', async () => {
	const screen = render(ProfileForm, props());

	await screen.getByRole('textbox', { name: 'Full name' }).fill('Jane Q. Doe');
	await screen.getByRole('button', { name: 'Save' }).click();

	await expect.element(screen.getByText('Profile saved.')).toBeInTheDocument();
});

test('a save is reported up, and a refused one is not', async () => {
	// The console layout holds the same person. Unless it hears about a save,
	// leaving this screen and coming back shows the old name again.
	const onsaved = vi.fn();
	const fetchFn = vi
		.fn()
		.mockResolvedValueOnce(Response.json({ error: { code: 'INTERNAL_ERROR' } }, { status: 500 }))
		.mockResolvedValueOnce(Response.json({ data: { full_name: 'Jane Q. Doe' } }));
	const screen = render(ProfileForm, props({ fetchFn, onsaved }));

	await screen.getByRole('textbox', { name: 'Full name' }).fill('Jane Q. Doe');
	await screen.getByRole('button', { name: 'Save' }).click();
	await expect.element(screen.getByText('Something went wrong on our side.')).toBeInTheDocument();
	expect(onsaved).not.toHaveBeenCalled();

	await screen.getByRole('button', { name: 'Save' }).click();
	await vi.waitFor(() => expect(onsaved).toHaveBeenCalledOnce());
});

test('an empty name is caught on blur, in the spec’s words, and never sent', async () => {
	const fetchFn = props().fetchFn;
	const screen = render(ProfileForm, props({ fetchFn }));

	const name = screen.getByRole('textbox', { name: 'Full name' });
	await name.fill('   ');
	await userEvent.tab();

	await expect.element(name).toHaveAccessibleDescription('Please add your name.');

	await screen.getByRole('button', { name: 'Save' }).click();
	expect(fetchFn).not.toHaveBeenCalled();
});

test('a refused save keeps every edit and says why', async () => {
	const fetchFn = vi.fn(async () =>
		Response.json({ error: { code: 'INTERNAL_ERROR', message: 'boom' } }, { status: 500 })
	) as unknown as typeof fetch;
	const screen = render(ProfileForm, props({ fetchFn }));

	await screen.getByRole('textbox', { name: 'Full name' }).fill('Jane Q. Doe');
	await screen.getByRole('button', { name: 'Save' }).click();

	await expect.element(screen.getByText('Something went wrong on our side.')).toBeInTheDocument();
	await expect
		.element(screen.getByRole('textbox', { name: 'Full name' }))
		.toHaveValue('Jane Q. Doe');
});

test('after a refused save, trying again sends the same change again', async () => {
	// The rollback half of "optimistic, rollback on failure": the screen
	// assumed the save would land, and when it did not, what it believes is
	// stored goes back. Otherwise the retry would compute its changes against
	// a save that never happened and send nothing for the bio.
	const fetchFn = vi
		.fn()
		.mockResolvedValueOnce(Response.json({ error: { code: 'INTERNAL_ERROR' } }, { status: 500 }))
		.mockResolvedValueOnce(Response.json({ data: { full_name: 'Jane Doe', bio: 'Rust.' } }));
	const screen = render(ProfileForm, props({ fetchFn }));

	await screen.getByRole('textbox', { name: 'Bio' }).fill('Rust.');
	await screen.getByRole('button', { name: 'Save' }).click();
	await expect.element(screen.getByText('Something went wrong on our side.')).toBeInTheDocument();

	await screen.getByRole('button', { name: 'Save' }).click();

	await vi.waitFor(() =>
		expect(sent(fetchFn)).toEqual([
			{ full_name: 'Jane Doe', bio: 'Rust.' },
			{ full_name: 'Jane Doe', bio: 'Rust.' }
		])
	);
});

test('has no WCAG 2.2 AA violations', async () => {
	const screen = render(ProfileForm, props());

	await expectNoA11yViolations(screen.container, UNSTYLED_GEOMETRY);
});

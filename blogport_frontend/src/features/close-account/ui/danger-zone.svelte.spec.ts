import { expect, test, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { expectNoA11yViolations } from '$lib/shared/test/a11y';
import DangerZone from './danger-zone.svelte';

/**
 * The Danger zone — Screen / Account 68:146, J10. "Put closure behind its own
 * door... containing exactly one action", and "Require typing the username to
 * enable the button."
 */

const UNSTYLED_GEOMETRY = { rules: { 'target-size': { enabled: false } } };

const props = (over: Record<string, unknown> = {}) => ({
	username: 'janedoe',
	holdings: { posts: 24, projects: 8, resumes: 3 },
	fetchFn: vi.fn(async () => new Response(null, { status: 204 })) as unknown as typeof fetch,
	onclosed: () => {},
	...over
});

test('says what goes dark before anyone presses anything', async () => {
	const screen = render(DangerZone, props());

	await expect.element(screen.getByRole('region', { name: 'Danger zone' })).toBeInTheDocument();
	await expect
		.element(
			screen.getByText(
				'Closing your account takes down 24 posts, 8 projects and 3 résumés. Your public pages stop resolving.'
			)
		)
		.toBeInTheDocument();
	await expect
		.element(
			screen.getByText(
				'You will be asked to type your username to confirm. Reopening requires contacting support.'
			)
		)
		.toBeInTheDocument();
});

test('the one action asks first, and asks for the username', async () => {
	const fetchFn = props().fetchFn;
	const screen = render(DangerZone, props({ fetchFn }));

	await screen.getByRole('button', { name: 'Close my account' }).click();

	const dialog = screen.getByRole('dialog', { name: 'Close your account?' });
	await expect.element(dialog).toBeInTheDocument();
	// J10's soft-delete copy — "Do not promise deletion the backend does not
	// perform" — and the no-reactivation branch: "reopening requires
	// contacting support, since the UI cannot offer it."
	await expect
		.element(dialog)
		.toHaveAccessibleDescription(
			'Your account will be closed and your public pages taken down. Reopening requires contacting support.'
		);
	await expect.element(screen.getByText('janedoe', { exact: true })).toBeInTheDocument();
	expect(fetchFn).not.toHaveBeenCalled();
});

test('typed exactly, it closes the account and leaves', async () => {
	const onclosed = vi.fn();
	const fetchFn = props().fetchFn;
	const screen = render(DangerZone, props({ fetchFn, onclosed }));

	await screen.getByRole('button', { name: 'Close my account' }).click();
	await screen.getByRole('textbox').fill('janedoe');
	await screen.getByRole('dialog').getByRole('button', { name: 'Close my account' }).click();

	await vi.waitFor(() => expect(onclosed).toHaveBeenCalledOnce());
	expect(fetchFn).toHaveBeenCalledWith('/api/users/me', { method: 'DELETE' });
});

test('a refused closure is said inside the dialog, and nobody is sent away', async () => {
	const onclosed = vi.fn();
	const fetchFn = vi.fn(async () =>
		Response.json({ error: { code: 'INTERNAL_ERROR' } }, { status: 500 })
	) as unknown as typeof fetch;
	const screen = render(DangerZone, props({ fetchFn, onclosed }));

	await screen.getByRole('button', { name: 'Close my account' }).click();
	await screen.getByRole('textbox').fill('janedoe');
	await screen.getByRole('dialog').getByRole('button', { name: 'Close my account' }).click();

	await expect
		.element(screen.getByRole('dialog').getByText('Something went wrong on our side.'))
		.toBeInTheDocument();
	expect(onclosed).not.toHaveBeenCalled();
});

test('has no WCAG 2.2 AA violations', async () => {
	const screen = render(DangerZone, props());

	await expectNoA11yViolations(screen.container, UNSTYLED_GEOMETRY);
});

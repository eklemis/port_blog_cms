import { expect, test, vi } from 'vitest';
import { UNEXPECTED } from '$lib/shared/lib/api-failure';
import { closeAccount } from './close-account';

/** "Close my account" — J10, `DELETE /api/users/me`, through the proxy. */

test('asks the proxy to close the account', async () => {
	const fetchFn = vi.fn().mockResolvedValue(new Response(null, { status: 204 }));

	const result = await closeAccount(fetchFn);

	expect(fetchFn).toHaveBeenCalledWith('/api/users/me', { method: 'DELETE' });
	expect(result).toEqual({ ok: true });
});

test('a refusal is said, not swallowed — the account is still open', async () => {
	const fetchFn = vi
		.fn()
		.mockResolvedValue(
			Response.json({ error: { code: 'INTERNAL_ERROR', message: 'boom' } }, { status: 500 })
		);

	const result = await closeAccount(fetchFn);

	expect(result).toEqual({ ok: false, message: UNEXPECTED, kind: 'notOurs' });
});

test('an unreachable server is a failure, never a closure', async () => {
	const fetchFn = vi.fn().mockRejectedValue(new TypeError('offline'));

	const result = await closeAccount(fetchFn);

	expect(result).toMatchObject({ ok: false, message: UNEXPECTED });
});

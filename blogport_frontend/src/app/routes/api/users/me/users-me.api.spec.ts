import { beforeEach, expect, test, vi } from 'vitest';

const fetchImpl = vi.fn();
const logout = vi.fn();

let unreachable: Error | null = null;

vi.mock('$lib/shared/api/backend.server', () => ({
	authenticatedFetch: async (...args: unknown[]) => {
		if (unreachable) throw unreachable;
		return fetchImpl(...args);
	}
}));

vi.mock('$lib/shared/api/client', () => ({
	POST: (...args: unknown[]) => logout(...args)
}));

const { PUT, DELETE } = await import('./+server');

/**
 * `/api/users/me` — the account screen's two writes, J10.
 *
 * The browser cannot reach the API itself: the access token is in an httpOnly
 * cookie, so the profile form and the Danger zone both write through here.
 */

const cookies = () => {
	const jar = new Map([
		['access_token', 'a-1'],
		['refresh_token', 'r-1']
	]);
	return {
		get: vi.fn((name: string) => jar.get(name)),
		set: vi.fn(),
		delete: vi.fn((name: string) => jar.delete(name)),
		jar
	};
};

const event = (method: string, body?: unknown) => ({
	request: new Request('http://app.test', {
		method,
		body: body === undefined ? undefined : JSON.stringify(body)
	}),
	cookies: cookies()
});

beforeEach(() => {
	unreachable = null;
	fetchImpl.mockReset();
	logout.mockReset();
	logout.mockResolvedValue({});
});

test('a save relays the body as written, bio included', async () => {
	fetchImpl.mockResolvedValue({
		ok: true,
		status: 200,
		json: async () => ({ data: { full_name: 'Jane Doe', bio: 'Rust.' } })
	});

	const response = await PUT(event('PUT', { full_name: 'Jane Doe', bio: 'Rust.' }) as never);

	const [, path, init] = fetchImpl.mock.calls[0] as [unknown, string, RequestInit];
	expect(path).toBe('/api/users/me');
	expect(init.method).toBe('PUT');
	expect(JSON.parse(String(init.body))).toEqual({ full_name: 'Jane Doe', bio: 'Rust.' });
	expect(response.status).toBe(200);
	expect(await response.json()).toEqual({ data: { full_name: 'Jane Doe', bio: 'Rust.' } });
});

test('a name-only save does not grow a bio on the way through', async () => {
	// VALIDATION.md: "If your form serialises untouched fields as null, a
	// name-only edit will wipe a bio." Absent has to stay absent.
	fetchImpl.mockResolvedValue({ ok: true, status: 200, json: async () => ({ data: {} }) });

	await PUT(event('PUT', { full_name: 'Jane Doe' }) as never);

	const [, , init] = fetchImpl.mock.calls[0] as [unknown, string, RequestInit];
	expect(JSON.parse(String(init.body))).toEqual({ full_name: 'Jane Doe' });
});

test('a refused save keeps its code, so the field can say why', async () => {
	fetchImpl.mockResolvedValue({
		ok: false,
		status: 400,
		json: async () => ({ error: { code: 'INVALID_FULL_NAME', message: 'Too long' } })
	});

	const response = await PUT(event('PUT', { full_name: 'x' }) as never);

	expect(response.status).toBe(400);
	expect(await response.json()).toEqual({
		error: { code: 'INVALID_FULL_NAME', message: 'Too long' }
	});
});

test('closing the account ends the session in this browser', async () => {
	fetchImpl.mockResolvedValue({ ok: true, status: 204, json: async () => null });
	const e = event('DELETE');

	const response = await DELETE(e as never);

	const [, path, init] = fetchImpl.mock.calls[0] as [unknown, string, RequestInit];
	expect(path).toBe('/api/users/me');
	expect(init.method).toBe('DELETE');
	expect(response.status).toBe(204);
	// J10: "Clear tokens, clear the cookie". The refresh token is handed to
	// logout first so it is blacklisted rather than merely forgotten.
	expect(logout).toHaveBeenCalledWith('/api/auth/logout', { body: { refresh_token: 'r-1' } });
	expect(e.cookies.jar.has('access_token')).toBe(false);
	expect(e.cookies.jar.has('refresh_token')).toBe(false);
});

test('a refused closure leaves the session exactly as it was', async () => {
	fetchImpl.mockResolvedValue({
		ok: false,
		status: 401,
		json: async () => ({ error: { code: 'TOKEN_EXPIRED', message: 'Expired' } })
	});
	const e = event('DELETE');

	const response = await DELETE(e as never);

	expect(response.status).toBe(401);
	expect(await response.json()).toEqual({ error: { code: 'TOKEN_EXPIRED', message: 'Expired' } });
	expect(logout).not.toHaveBeenCalled();
	expect(e.cookies.jar.has('access_token')).toBe(true);
});

test('an unreachable API is a 502, not a closed account', async () => {
	unreachable = new Error('ECONNREFUSED');
	const e = event('DELETE');

	const response = await DELETE(e as never);

	expect(response.status).toBe(502);
	expect(e.cookies.jar.has('refresh_token')).toBe(true);
});

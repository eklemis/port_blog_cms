import { json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { backendBaseUrl } from '$lib/shared/config/backend';
import { authenticatedFetch } from '$lib/shared/api/backend.server';
import { POST as backendPOST } from '$lib/shared/api/client';
import type { components } from '$lib/shared/api/v1';
import { ACCESS_COOKIE, REFRESH_COOKIE, clearAuthCookies } from '$lib/shared/auth/cookies.server';

export const GET: RequestHandler = async ({ fetch, cookies }) => {
	const accessToken = cookies.get(ACCESS_COOKIE);

	if (!accessToken) {
		return json({ error: 'Missing access token' }, { status: 401 });
	}

	const res = await fetch(`${backendBaseUrl}/api/users/me`, {
		method: 'GET',
		headers: {
			accept: 'application/json',
			authorization: `Bearer ${accessToken}`
		}
	});

	if (!res.ok) {
		const body = await res.json().catch(() => null);
		return json(body ?? { error: 'Unauthorized' }, { status: res.status });
	}

	const body = await res.json();

	// Your backend returns:
	// { success: true, data: { email, full_name, user_id, username } }

	return json(body.data);
};

type ErrorDetail = components['schemas']['ErrorDetail'];

const UNSHAPED: ErrorDetail = { code: 'INTERNAL_ERROR', message: 'An unexpected error occurred' };

function detailOf(body: unknown): ErrorDetail {
	const shaped = (body as { error?: ErrorDetail } | undefined)?.error;
	return shaped?.code ? shaped : UNSHAPED;
}

/**
 * `PUT /api/users/me` — the account screen's Save, J10.
 *
 * The body is relayed as text. Which keys it carries is the form's decision and
 * a load-bearing one: `bio` absent leaves the bio alone, `null` clears it
 * (VALIDATION.md, Partial updates), so a route that rebuilt the body from the
 * fields it knows would have to guess, and a guess of `null` wipes someone's
 * bio on a name-only edit. The refusal keeps its code, because
 * `INVALID_FULL_NAME` is said under the field it names.
 */
export const PUT: RequestHandler = async (event) => {
	const body = await event.request.text();

	let response: Response;

	try {
		response = await authenticatedFetch(event, '/api/users/me', {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body
		});
	} catch {
		return json({ error: UNSHAPED }, { status: 502 });
	}

	const payload = await response.json().catch(() => null);

	if (!response.ok) return json({ error: detailOf(payload) }, { status: response.status });

	return json({ data: (payload as { data?: unknown })?.data ?? null });
};

/**
 * `DELETE /api/users/me` — "Close my account", J10's last step.
 *
 * The API soft-deletes the row and answers 204; from then on every call with
 * these tokens is `403 USER_DELETED`. "Exit completely" is this route's half of
 * that: the refresh token is handed to logout so it is blacklisted rather than
 * merely forgotten, then both cookies go.
 *
 * Only on success. A refusal — an expired session, an unreachable API — leaves
 * the account open, so it must leave the session open too: clearing cookies on
 * a closure that did not happen signs someone out of an account that still
 * exists, and tells them nothing about why.
 */
export const DELETE: RequestHandler = async (event) => {
	let response: Response;

	try {
		response = await authenticatedFetch(event, '/api/users/me', { method: 'DELETE' });
	} catch {
		return json({ error: UNSHAPED }, { status: 502 });
	}

	if (!response.ok) {
		const payload = await response.json().catch(() => null);
		return json({ error: detailOf(payload) }, { status: response.status });
	}

	const refresh = event.cookies.get(REFRESH_COOKIE);
	await backendPOST('/api/auth/logout', { body: { refresh_token: refresh ?? null } }).catch(
		() => undefined
	);

	clearAuthCookies(event.cookies);

	return new Response(null, { status: 204 });
};

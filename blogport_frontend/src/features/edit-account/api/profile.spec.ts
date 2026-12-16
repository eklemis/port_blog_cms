import { expect, test, vi } from 'vitest';
import { FULL_NAME_REQUIRED } from '$lib/shared/lib/full-name';
import { UNEXPECTED } from '$lib/shared/lib/api-failure';
import { profileChanges, saveProfile } from './profile';

/**
 * The account screen's Save — J10, `PUT /api/users/me`.
 *
 * The frame says the rule in its own footer: "Untouched fields are never sent
 * — a name-only edit will not wipe your bio."
 */

const SAVED = { full_name: 'Jane Doe', bio: 'Backend engineer, mostly Rust.' };

// ── what is sent ────────────────────────────────────────────────────────────

test('a name-only edit sends no bio at all', () => {
	expect(profileChanges(SAVED, { full_name: 'Jane Q. Doe', bio: SAVED.bio })).toEqual({
		full_name: 'Jane Q. Doe'
	});
});

test('the name always goes, because the API requires it', () => {
	// `UpdateUserRequest.full_name` is not optional: a bio-only body is refused.
	expect(profileChanges(SAVED, { full_name: 'Jane Doe', bio: 'Rust.' })).toEqual({
		full_name: 'Jane Doe',
		bio: 'Rust.'
	});
});

test('an emptied bio is cleared with null, not saved as an empty string', () => {
	expect(profileChanges(SAVED, { full_name: 'Jane Doe', bio: '   ' })).toEqual({
		full_name: 'Jane Doe',
		bio: null
	});
});

test('a bio that was never written and is still empty is not touched', () => {
	expect(profileChanges({ full_name: 'Jane', bio: null }, { full_name: 'Jane', bio: '' })).toEqual({
		full_name: 'Jane'
	});
});

test('the name is trimmed, as the server would', () => {
	expect(profileChanges(SAVED, { full_name: '  Jane  ', bio: SAVED.bio })).toEqual({
		full_name: 'Jane'
	});
});

// ── the call ────────────────────────────────────────────────────────────────

const answer = (status: number, body: unknown) =>
	vi.fn().mockResolvedValue(new Response(JSON.stringify(body), { status }));

test('writes through the proxy and hands back what was stored', async () => {
	const fetchFn = answer(200, { data: { full_name: 'Jane Q. Doe', bio: SAVED.bio } });

	const result = await saveProfile(SAVED, { full_name: 'Jane Q. Doe' }, fetchFn);

	const [path, init] = fetchFn.mock.calls[0] as [string, RequestInit];
	expect(path).toBe('/api/users/me');
	expect(init.method).toBe('PUT');
	expect(JSON.parse(String(init.body))).toEqual({ full_name: 'Jane Q. Doe' });
	expect(result).toEqual({ ok: true, profile: { full_name: 'Jane Q. Doe', bio: SAVED.bio } });
});

test('a response that leaves out the bio does not blank it on screen', async () => {
	// `bio` is optional on `UpdateUserResponse`. Reading its absence as null
	// would show a name-only save as having wiped the bio it carefully kept.
	const fetchFn = answer(200, { data: { full_name: 'Jane Q. Doe' } });

	const result = await saveProfile(SAVED, { full_name: 'Jane Q. Doe' }, fetchFn);

	expect(result).toEqual({ ok: true, profile: { full_name: 'Jane Q. Doe', bio: SAVED.bio } });
});

test('INVALID_FULL_NAME is said under the name field', async () => {
	const fetchFn = answer(400, { error: { code: 'INVALID_FULL_NAME', message: 'nope' } });

	const result = await saveProfile(SAVED, { full_name: 'x' }, fetchFn);

	expect(result).toEqual({
		ok: false,
		field: 'full_name',
		message: FULL_NAME_REQUIRED,
		kind: 'field'
	});
});

test('anything else is a failure of the save, not of a field', async () => {
	const fetchFn = answer(500, { error: { code: 'INTERNAL_ERROR', message: 'boom' } });

	const result = await saveProfile(SAVED, { full_name: 'Jane' }, fetchFn);

	expect(result).toEqual({ ok: false, message: UNEXPECTED, kind: 'notOurs' });
});

test('a network failure is ours to say, not a crash', async () => {
	const fetchFn = vi.fn().mockRejectedValue(new TypeError('offline'));

	const result = await saveProfile(SAVED, { full_name: 'Jane' }, fetchFn);

	expect(result).toMatchObject({ ok: false, message: UNEXPECTED });
});

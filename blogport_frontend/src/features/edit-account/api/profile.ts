import { UNEXPECTED } from '$lib/shared/lib/api-failure';
import { handlingClass, type HandlingClass } from '$lib/shared/lib/error-class';
import { FULL_NAME_REQUIRED } from '$lib/shared/lib/full-name';

/**
 * Saving the account's profile — J10, `PUT /api/users/me`.
 *
 * **J10 says only `full_name` is editable, and the API has moved on.**
 * `UpdateUserRequest` now takes `bio` and `locale` as well, and Screen /
 * Account 68:146 draws the Bio field with them. The frame and the API agree;
 * the journey table is the stale one.
 *
 * What goes over the wire is the whole of the risk here. `bio` is a partial
 * field — absent leaves it, `null` clears it — so the frame's footer is the
 * rule: "Untouched fields are never sent — a name-only edit will not wipe your
 * bio." `full_name` is the exception, because the API requires it on every
 * call; sending it unchanged is how a bio-only edit is expressed.
 */

type Fetch = typeof globalThis.fetch;

const mine: Fetch = (...args) => globalThis.fetch(...args);

export type Profile = { full_name: string; bio: string | null };

export type ProfileChanges = { full_name: string; bio?: string | null };

export type ProfileResult =
	| { ok: true; profile: Profile }
	| { ok: false; field?: 'full_name'; message: string; kind: HandlingClass };

/** What the form sends, given what is stored and what is on screen. */
export function profileChanges(saved: Profile, draft: { full_name: string; bio: string }) {
	const changes: ProfileChanges = { full_name: draft.full_name.trim() };

	// An emptied bio is a cleared bio. An empty string would be stored as a bio
	// of nothing, which the public page would then render as a blank line.
	const bio = draft.bio.trim() === '' ? null : draft.bio;
	if (bio !== saved.bio) changes.bio = bio;

	return changes;
}

/**
 * `saved` is what the screen believed was stored. It is what fills in anything
 * the response leaves out — `bio` is optional on `UpdateUserResponse`, and its
 * absence means "not reported", never "cleared".
 */
export async function saveProfile(
	saved: Profile,
	changes: ProfileChanges,
	fetchFn: Fetch = mine
): Promise<ProfileResult> {
	let response: Response;

	try {
		response = await fetchFn('/api/users/me', {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(changes)
		});
	} catch {
		return { ok: false, message: UNEXPECTED, kind: 'notOurs' };
	}

	const body = (await response.json().catch(() => null)) as {
		data?: Partial<Profile>;
		error?: { code?: string };
	} | null;

	if (!response.ok) {
		const code = body?.error?.code;

		// §02: "INVALID_FULL_NAME — 400. Inline under the field". The API's
		// rule is non-empty and at most 100; the field already caps the length,
		// so empty is the only way to reach this, and that has copy.
		if (code === 'INVALID_FULL_NAME') {
			return { ok: false, field: 'full_name', message: FULL_NAME_REQUIRED, kind: 'field' };
		}

		return { ok: false, message: UNEXPECTED, kind: handlingClass(code) };
	}

	const data = body?.data ?? {};
	const sent: Profile = { ...saved, ...changes };

	return {
		ok: true,
		profile: {
			full_name: data.full_name ?? sent.full_name,
			bio: data.bio === undefined ? sent.bio : data.bio
		}
	};
}

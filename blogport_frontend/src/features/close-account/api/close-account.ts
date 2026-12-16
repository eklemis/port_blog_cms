import { UNEXPECTED } from '$lib/shared/lib/api-failure';
import { handlingClass, type HandlingClass } from '$lib/shared/lib/error-class';

/**
 * "Close my account" — J10, `DELETE /api/users/me`.
 *
 * A soft delete: the row survives, so nothing here promises erasure. The proxy
 * ends the session on success; this only reports whether it happened. The
 * caller must wait for the answer before leaving — Forms Spec: "account
 * closure — wait for the server. Optimism about an irreversible action" is the
 * one kind that cannot be rolled back.
 */

type Fetch = typeof globalThis.fetch;

const mine: Fetch = (...args) => globalThis.fetch(...args);

export type CloseResult = { ok: true } | { ok: false; message: string; kind: HandlingClass };

export async function closeAccount(fetchFn: Fetch = mine): Promise<CloseResult> {
	let response: Response;

	try {
		response = await fetchFn('/api/users/me', { method: 'DELETE' });
	} catch {
		return { ok: false, message: UNEXPECTED, kind: 'notOurs' };
	}

	if (response.ok) return { ok: true };

	const body = (await response.json().catch(() => null)) as { error?: { code?: string } } | null;

	return { ok: false, message: UNEXPECTED, kind: handlingClass(body?.error?.code) };
}

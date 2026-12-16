/**
 * A person's full name — VALIDATION.md: "Trimmed, non-empty, at most 100
 * characters", refused with `INVALID_FULL_NAME`.
 *
 * Asked for twice: on register, and on the account screen's Profile. The rule
 * lives here so the two cannot come to disagree about what a name is.
 */

/** Forms & Interaction Spec §03, the Register table. */
export const FULL_NAME_REQUIRED = 'Please add your name.';

export const FULL_NAME_MAX = 100;

/** Non-empty once trimmed. Not a format — names are not a format. */
export function fullNameError(raw: string): string | undefined {
	return raw.trim().length === 0 ? FULL_NAME_REQUIRED : undefined;
}

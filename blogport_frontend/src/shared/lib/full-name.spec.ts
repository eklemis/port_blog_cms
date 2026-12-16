import { expect, test } from 'vitest';
import { FULL_NAME_MAX, FULL_NAME_REQUIRED, fullNameError } from './full-name';

/**
 * The one rule a full name has — VALIDATION.md: "Trimmed, non-empty, at most
 * 100 characters". Shared because two forms ask for it: register, and the
 * account screen's Profile.
 */

test('a name is required, in the spec’s words', () => {
	expect(fullNameError('')).toBe(FULL_NAME_REQUIRED);
	expect(fullNameError('   ')).toBe(FULL_NAME_REQUIRED);
});

test('any non-empty name will do — it is not a format', () => {
	expect(fullNameError('Jane Doe')).toBeUndefined();
	expect(fullNameError('Ursula K. Le Guin')).toBeUndefined();
	expect(fullNameError('陳大文')).toBeUndefined();
});

test('the cap is the server’s', () => {
	expect(FULL_NAME_MAX).toBe(100);
});

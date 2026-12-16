import { expect, test } from 'vitest';
import { consequence } from './consequence';

/**
 * The Danger zone's sentence — Screen / Account 68:146: "Closing your account
 * takes down 24 posts, 8 projects and 3 résumés. Your public pages stop
 * resolving." J10: "Make the consequence concrete before confirming".
 */

test('names what goes dark, with counts', () => {
	expect(consequence({ posts: 24, projects: 8, resumes: 3 })).toBe(
		'Closing your account takes down 24 posts, 8 projects and 3 résumés. Your public pages stop resolving.'
	);
});

test('one of a thing is one of a thing', () => {
	expect(consequence({ posts: 1, projects: 1, resumes: 1 })).toBe(
		'Closing your account takes down 1 post, 1 project and 1 résumé. Your public pages stop resolving.'
	);
});

test('a count it could not get is not a zero', () => {
	// "No posts" would read as nothing to lose. When a number is missing the
	// sentence says what goes, without claiming how much.
	expect(consequence(null)).toBe(
		'Closing your account takes down your posts, projects and résumés. Your public pages stop resolving.'
	);
});

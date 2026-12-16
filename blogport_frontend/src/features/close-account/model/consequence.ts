/**
 * What closing the account takes down, in the frame's words.
 *
 * `null` when the counts could not be had. The sentence then says what goes
 * without saying how much — a zero here would tell someone they have nothing
 * to lose, which is the one wrong answer a Danger zone cannot give.
 */

export type Holdings = { posts: number; projects: number; resumes: number };

function count(n: number, one: string, many: string): string {
	return `${n} ${n === 1 ? one : many}`;
}

const AFTER = 'Your public pages stop resolving.';

export function consequence(holdings: Holdings | null): string {
	if (!holdings) {
		return `Closing your account takes down your posts, projects and résumés. ${AFTER}`;
	}

	const { posts, projects, resumes } = holdings;

	return (
		`Closing your account takes down ${count(posts, 'post', 'posts')}, ` +
		`${count(projects, 'project', 'projects')} and ${count(resumes, 'résumé', 'résumés')}. ${AFTER}`
	);
}

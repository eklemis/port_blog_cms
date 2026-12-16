/**
 * The phone header's one action, when it is something a screen does rather
 * than somewhere to go.
 *
 * `mobileChrome` still decides which screens have an action and what it is
 * called, so the server draws the button and no screen can declare a header
 * the nav disagrees with. The screen only lends it something to run.
 *
 * Module state is safe here because only an effect writes it, and effects do
 * not run on the server: no request can see another's.
 */
export type HeaderAction = {
	run: () => void;
	/** Read live, so the header is busy for as long as the screen is. */
	readonly loading?: boolean;
};

let current = $state.raw<HeaderAction | null>(null);

export function headerAction(): HeaderAction | null {
	return current;
}

/** Call while a component initialises. Withdrawn when that component goes. */
export function useHeaderAction(action: HeaderAction): void {
	$effect(() => {
		current = action;

		return () => {
			// On a navigation the next screen may already have put its own here.
			if (current === action) current = null;
		};
	});
}

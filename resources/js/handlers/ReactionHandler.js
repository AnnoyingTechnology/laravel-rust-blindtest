import { DOMHelper } from '../utils/DOMHelper';

// Each chat line shows its reactions as chips: an emoji, how many players reacted with it, and who
// on hover. This player's own reactions are highlighted. Clicking a chip toggles the same reaction.
export class ReactionHandler {
    constructor() {
        this.username = document.querySelector('meta[name="username"]').content;
    }

    handleReactions({ uuid, reactions }) {
        // A line from before this page loaded isn't in its log.
        const line = document.querySelector(`[data-line="${CSS.escape(uuid)}"]`);
        if (!line) return;

        const chips = line.querySelector('.reactions');
        const focusedEmoji = chips.contains(document.activeElement) ? document.activeElement.dataset.emoji : null;
        const wasScrolledToBottom = DOMHelper.isScrolledToBottom();

        chips.replaceChildren(...reactions.map(reaction => this.createChip(reaction)));

        // Keep the keyboard focus on the chip just pressed, or on its line once the chip is gone.
        if (focusedEmoji) {
            const chip = [...chips.children].find(chip => chip.dataset.emoji === focusedEmoji);
            (chip ?? line).focus();
        }
        if (wasScrolledToBottom) DOMHelper.scrollToBottom();
    }

    createChip({ emoji, count, players }) {
        const mine = players.includes(this.username);
        const chip = DOMHelper.createElement('button', [
            'reaction', 'btn', 'btn-sm', 'rounded-pill', mine ? 'btn-outline-info' : 'btn-outline-secondary',
        ], null, `${emoji} ${count}`);
        chip.type = 'button';
        chip.dataset.emoji = emoji;
        chip.title = players.join(', ');
        chip.setAttribute('aria-pressed', mine);
        return chip;
    }
}

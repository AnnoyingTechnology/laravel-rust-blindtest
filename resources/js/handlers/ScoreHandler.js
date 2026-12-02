import { DOMHelper } from '../utils/DOMHelper';

export class ScoreHandler {
    handleScoresReset() {
        DOMHelper.appendToMessages(DOMHelper.createElement(
            'div', ['d-flex', 'justify-content-end', 'mb-2', 'badge'], null, 'Scores have been reset'
        ));
        DOMHelper.scrollToBottom();
    }

    handleScoreIncrease({ scores }) {
        document.getElementById('scoreboard').replaceChildren(
            ...scores.map(({ username, score }) => DOMHelper.createElement(
                'span', ['badge', 'text-warning'], null, `${username} · ${Number(score.toFixed(2))}`
            ))
        );
    }
}

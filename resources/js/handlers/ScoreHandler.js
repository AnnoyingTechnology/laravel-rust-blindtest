import { DOMHelper } from '../utils/DOMHelper';

// The scoreboard lists the players in the room, as the presence channel reports them, with their scores.
export class ScoreHandler {
    constructor() {
        this.scores = this.byUsername(JSON.parse(document.getElementById('scoreboard').dataset.scores));
        this.players = new Map();
    }

    byUsername(scores) {
        return new Map(scores.map(({ username, score }) => [username, score]));
    }

    handleHere(players) {
        this.players = new Map(players.map(player => [player.username, player]));
        this.render();
    }

    handleJoining(player) {
        this.players.set(player.username, player);
        this.render();
    }

    handleLeaving(player) {
        this.players.delete(player.username);
        this.render();
    }

    handleScoresReset() {
        DOMHelper.appendToMessages(DOMHelper.createElement(
            'div', ['d-flex', 'justify-content-end', 'mb-2', 'badge'], null, 'Scores have been reset'
        ));
        DOMHelper.scrollToBottom();
    }

    handleScoreIncrease({ scores }) {
        this.scores = this.byUsername(scores);
        this.render();
    }

    render() {
        // A player who joined after this page loaded has no score yet.
        const score = ({ username }) => this.scores.get(username) ?? 0;
        const players = [...this.players.values()]
            .sort((a, b) => score(b) - score(a) || a.username.localeCompare(b.username));
        document.getElementById('scoreboard').replaceChildren(...players.map(player => DOMHelper.createElement(
            'span', ['badge'], null, `${player.username} · ${Number(score(player).toFixed(2))}`, ['color:' + player.color]
        )));
    }
}

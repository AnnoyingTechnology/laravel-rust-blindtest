import { DOMHelper } from '../utils/DOMHelper';

// The players whose room page is open, as the presence channel reports them.
export class PresenceHandler {
    constructor() {
        this.players = new Map();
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

    render() {
        const players = [...this.players.values()].sort((a, b) => a.username.localeCompare(b.username));
        document.getElementById('presence').replaceChildren(
            ...players.map(({ username, color }) => DOMHelper.createElement('span', [], null, username, ['color:' + color]))
        );
    }
}

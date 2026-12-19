import { DOMHelper } from '../utils/DOMHelper';

export class TrackHandler {
    setupAudio() {
        const button = document.getElementById('enableAudio');
        button.addEventListener('click', () => this.playAudio());
        if (document.getElementById('audioplayer').getAttribute('src')) this.playAudio();
    }

    handleNewTrack(e) {
        document.getElementById('status').textContent = '';
        const infoElement = this.createInfoElement('New track playing');
        DOMHelper.appendToMessages(infoElement);
        this.playTrack(e.url);
        DOMHelper.scrollToBottom();
    }

    handleFastForward(e) {
        const audioPlayer = document.getElementById('audioplayer');
        if (Number.isFinite(audioPlayer.duration)) {
            audioPlayer.currentTime = Math.min(audioPlayer.duration, audioPlayer.currentTime + 30);
        }
        DOMHelper.scrollToBottom();
    }

    handleGiveUp(e) {
        const giveUpElement = this.createGiveUpElement(e);
        DOMHelper.appendToMessages(giveUpElement);
        DOMHelper.scrollToBottom();
    }

    handleClues(e) {
        const cluesElement = this.createCluesElement(e);
        DOMHelper.appendToMessages(cluesElement);
        DOMHelper.scrollToBottom();
    }

    handleArtwork(e) {
        const container = DOMHelper.createElement('div', ['d-flex', 'justify-content-end', 'mb-2', 'me-2']);
        const image = DOMHelper.createElement('img', ['artwork-clue', 'rounded', 'animate__animated', 'animate__fadeIn']);
        image.src = e.url;
        image.alt = 'Cover art';
        container.appendChild(image);
        DOMHelper.appendToMessages(container);
        image.addEventListener('load', () => DOMHelper.scrollToBottom());
        DOMHelper.scrollToBottom();
    }

    handleTrackFound(e) {
        this.updateTrackFoundUI(e);
        DOMHelper.scrollToBottom();
    }

    playTrack(url) {
        const audio = document.getElementById('audioplayer');
        audio.src = url;
        audio.load();
        this.playAudio();
    }

    async playAudio() {
        const audio = document.getElementById('audioplayer');
        const button = document.getElementById('enableAudio');
        const src = audio.src;
        try {
            await audio.play();
            button.hidden = true;
        } catch (error) {
            if (audio.src !== src || error.name === 'AbortError') return;
            button.hidden = error.name !== 'NotAllowedError';
            if (button.hidden) document.getElementById('status').textContent = 'Could not play this track.';
        }
    }

    createInfoElement(text) {
        return DOMHelper.createElement('div', ['d-flex', 'justify-content-end', 'mb-2', 'badge'], null, text);
    }

    createGiveUpElement(e) {
        const container = DOMHelper.createElement('div', ['d-flex', 'justify-content-end']);
		const insultElement = DOMHelper.createElement('span', ['mb-2', 'me-2', 'badge', 'text-light'], null, e.insult);

		let infoText;
		if (e.remix) {
			infoText = `${e.name} (${e.remix}) by ${e.artist}`;
		} else {
			infoText = `${e.name} by ${e.artist}`;
		}

		const infoElement = DOMHelper.createElement('span', ['mb-2', 'me-2', 'badge', 'text-info', 'animate__animated', 'animate__headShake'], null, infoText);

		container.appendChild(insultElement);
		container.appendChild(infoElement);
		return container;
    }

    createCluesElement(e) {
        const container = DOMHelper.createElement('div', ['d-flex', 'justify-content-end']);

		let infoText;
		if (e.remix) {
			infoText = `${e.name} (${e.remix}) by ${e.artist}`;
		} else {
			infoText = `${e.name} by ${e.artist}`;
		}

		const infoElement = DOMHelper.createElement('span', ['mb-2', 'me-2', 'badge', 'text-secondary', 'animate__animated', 'animate__headShake'], null, infoText);

		container.appendChild(infoElement);
		return container;
    }

    updateTrackFoundUI(e) {
        const message = document.getElementById(e.uuid);
        if (!message) return;
        message.classList.add('gradient-background', 'position-relative');
        const badge = DOMHelper.createElement('span', [
            'position-absolute', 'top-0', 'start-100', 'translate-middle', 'badge', 'rounded-pill',
            'bg-success', 'animate__animated', 'animate__bounceIn',
        ], null, `+${e.score} (${e.found})`);
        message.append(badge);
    }
}

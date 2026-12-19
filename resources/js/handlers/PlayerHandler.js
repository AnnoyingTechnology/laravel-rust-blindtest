import { DOMHelper } from '../utils/DOMHelper';

// The player widget: each answer shows a placeholder, then the latest clue, then the answer once
// found. The cover shows once revealed, and the bar follows the audio without letting anyone seek.
export class PlayerHandler {
    setupProgress() {
        const audio = document.getElementById('audioplayer');
        ['timeupdate', 'durationchange', 'emptied'].forEach(event => {
            audio.addEventListener(event, () => this.showProgress(audio));
        });
    }

    handleNewTrack() {
        this.hideAnswer('playerName');
        this.hideAnswer('playerArtist');
        const remix = document.getElementById('playerRemix');
        remix.className = '';
        remix.textContent = '';
        document.getElementById('playerArtwork').replaceChildren(
            DOMHelper.createElement('span', ['fa', 'fa-compact-disc', 'fa-2x'])
        );
    }

    handleTrackFound(e) {
        if (e.found === 'name') this.showAnswer('playerName', e.answer);
        if (e.found === 'artist') this.showAnswer('playerArtist', e.answer);
        if (e.found === 'remix') this.showRemix(e.answer);
    }

    handleClues(e) {
        this.showClue('playerName', e.name);
        this.showClue('playerArtist', e.artist);
        if (e.remix) this.showClue('playerRemix', `(${e.remix})`);
    }

    handleGiveUp(e) {
        this.showAnswer('playerName', e.name);
        this.showAnswer('playerArtist', e.artist);
        if (e.remix) this.showRemix(e.remix);
    }

    handleArtwork(e) {
        const image = DOMHelper.createElement('img', ['rounded-2', 'animate__animated', 'animate__fadeIn']);
        image.src = e.url;
        image.alt = 'Cover art';
        document.getElementById('playerArtwork').replaceChildren(image);
    }

    showProgress(audio) {
        const duration = Number.isFinite(audio.duration) ? audio.duration : 0;
        const position = duration ? Math.min(audio.currentTime, duration) : 0;
        const percent = duration ? position / duration * 100 : 0;
        const progress = document.getElementById('playerProgress');
        progress.setAttribute('aria-valuenow', Math.round(percent));
        progress.firstElementChild.style.width = `${percent}%`;
        document.getElementById('playerElapsed').textContent = this.formatTime(position);
        document.getElementById('playerDuration').textContent = this.formatTime(duration);
    }

    formatTime(seconds) {
        const whole = Math.floor(seconds);
        return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`;
    }

    showAnswer(id, text) {
        const element = document.getElementById(id);
        element.className = 'animate__animated animate__fadeIn';
        element.textContent = text;
    }

    showRemix(text) {
        const remix = document.getElementById('playerRemix');
        remix.className = '';
        remix.textContent = `(${text})`;
    }

    // A clue replaces the placeholder or an earlier clue, never a found answer.
    showClue(id, text) {
        const element = document.getElementById(id);
        if (!element.matches('.placeholder-wave, .clue, :empty')) return;
        element.className = 'clue';
        element.textContent = text;
    }

    // Bootstrap's loading placeholder, labelled for screen readers.
    hideAnswer(id) {
        const element = document.getElementById(id);
        element.className = 'placeholder-wave';
        element.replaceChildren(
            DOMHelper.createElement('span', ['placeholder']),
            DOMHelper.createElement('span', ['visually-hidden'], null, element.dataset.placeholder),
        );
    }
}

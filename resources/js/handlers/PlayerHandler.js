import { DOMHelper } from '../utils/DOMHelper';

// The player widget: answers appear once found, the cover once revealed, and the bar follows the
// audio without letting anyone seek.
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
        document.getElementById('playerRemix').textContent = '';
        document.getElementById('playerArtwork').replaceChildren(
            DOMHelper.createElement('span', ['fa', 'fa-compact-disc', 'fa-2x'])
        );
    }

    handleTrackFound(e) {
        if (e.found === 'name') this.showAnswer('playerName', e.answer);
        if (e.found === 'artist') this.showAnswer('playerArtist', e.answer);
        if (e.found === 'remix') this.showRemix(e.answer);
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
        element.textContent = text;
        element.classList.remove('hidden-answer');
        element.classList.add('animate__animated', 'animate__fadeIn');
    }

    showRemix(text) {
        document.getElementById('playerRemix').textContent = `(${text})`;
    }

    hideAnswer(id) {
        const element = document.getElementById(id);
        element.textContent = element.dataset.placeholder;
        element.classList.remove('animate__animated', 'animate__fadeIn');
        element.classList.add('hidden-answer');
    }
}

// The settings panel: the genres and the period a plain /next draws from, which every player shares.
// A change goes to the room when a genre is toggled or a handle released, and every browser then
// shows the settings the room sends back.
export class SettingsHandler {
    constructor(chatService, showError) {
        this.chatService = chatService;
        this.showError = showError;
        this.genres = [...document.querySelectorAll('#settings [name="genres"]')];
        // Without years in the library, the panel has no period slider.
        this.from = document.getElementById('fromYear');
        this.to = document.getElementById('toYear');
        // The room's latest settings, and this player's changes still on their way to the room.
        this.shown = this.chosen();
        this.saveTimer = null;
        this.saving = 0;
    }

    setup() {
        this.genres.forEach(genre => genre.addEventListener('change', () => this.save()));
        if (this.from) {
            [this.from, this.to].forEach(handle => {
                handle.addEventListener('input', () => this.keepApart(handle));
                handle.addEventListener('change', () => this.saveSoon());
            });
            this.showPeriod();
        }
        document.getElementById('resetSettings').addEventListener('click', () => this.reset());
    }

    handleSettings({ genres, from_year, to_year, summary }) {
        this.shown = { genres, from_year, to_year };
        // The echo of this player's earlier change would undo a later one still on its way.
        if (!this.changing()) this.showChoice(this.shown);
        const element = document.getElementById('settingsSummary');
        element.textContent = summary ?? '';
        element.title = summary ?? '';
        element.hidden = !summary;
    }

    // Every genre and the library's full period.
    reset() {
        this.showChoice({
            genres: [],
            from_year: this.from?.min,
            to_year: this.to?.max,
        });
        this.save();
    }

    // The settings as the panel shows them.
    chosen() {
        return {
            genres: this.genres.filter(genre => genre.checked).map(genre => genre.value),
            from_year: this.from ? Number(this.from.value) : null,
            to_year: this.to ? Number(this.to.value) : null,
        };
    }

    showChoice({ genres, from_year, to_year }) {
        this.genres.forEach(genre => { genre.checked = genres.includes(genre.value); });
        if (this.from) {
            this.from.value = from_year;
            this.to.value = to_year;
            this.showPeriod();
        }
    }

    // A handle stops where the other one is, so the first year never passes the last.
    keepApart(handle) {
        if (Number(this.from.value) > Number(this.to.value)) {
            handle.value = handle === this.from ? this.to.value : this.from.value;
        }
        this.showPeriod();
    }

    // Shows the chosen years, and highlights them on the track.
    showPeriod() {
        const min = Number(this.from.min);
        const max = Number(this.from.max);
        const from = Number(this.from.value);
        const to = Number(this.to.value);
        const position = (year) => max > min ? (year - min) / (max - min) : 0;
        const slider = this.from.parentElement;
        slider.style.setProperty('--from', position(from));
        slider.style.setProperty('--to', position(to));
        // Where both handles meet, the one on top can still move: From near the end, To near the start.
        this.from.classList.toggle('on-top', from > (min + max) / 2);
        document.getElementById('periodYears').textContent = from === to ? `${from}` : `${from}–${to}`;
    }

    // A pointer changes a handle once, on release, but a held arrow key changes it at every step.
    // Waiting until the handle rests sends the room one change.
    saveSoon() {
        clearTimeout(this.saveTimer);
        this.saveTimer = setTimeout(() => this.save(), 400);
    }

    save() {
        clearTimeout(this.saveTimer);
        this.saveTimer = null;
        this.saving++;
        this.chatService.updateSettings(this.chosen())
            .catch(error => this.showError(error, 'Could not change the settings.'))
            .then(() => {
                this.saving--;
                // The room's latest settings: this player's, another player's since, or the
                // earlier ones when the change failed.
                if (!this.changing()) this.showChoice(this.shown);
            });
    }

    changing() {
        return this.saveTimer !== null || this.saving > 0;
    }
}

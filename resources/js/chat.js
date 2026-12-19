import $ from "jquery";
import { MessageHandler } from './handlers/MessageHandler';
import { PlayerHandler } from './handlers/PlayerHandler';
import { TrackHandler } from './handlers/TrackHandler';
import { UserHandler } from './handlers/UserHandler';
import { ScoreHandler } from './handlers/ScoreHandler';
import { ReactionHandler } from './handlers/ReactionHandler';
import { SettingsHandler } from './handlers/SettingsHandler';
import { ChatService } from './services/ChatService';

// Configure CSRF
$.ajaxSetup({
    headers: {
        'X-CSRF-TOKEN': $('meta[name="csrf-token"]').attr('content')
    }
});

class ChatApplication {
    constructor() {
        this.messageHandler = new MessageHandler();
        this.trackHandler = new TrackHandler();
        this.playerHandler = new PlayerHandler();
        this.userHandler = new UserHandler();
        this.scoreHandler = new ScoreHandler();
        this.reactionHandler = new ReactionHandler();
        this.chatService = new ChatService();
        this.settingsHandler = new SettingsHandler(this.chatService, (error, fallback) => this.showError(error, fallback));
    }

    initialize() {
        this.setupEventListeners();
        this.setupInputHandler();
        this.setupButtonHandlers();
        this.setupReactionHandlers();
        this.settingsHandler.setup();
        this.trackHandler.setupAudio();
        this.playerHandler.setupProgress();
    }

    setupEventListeners() {
        window.Echo.channel('chatroom')
            .listen('.user.message', (e) => this.messageHandler.handleNewMessage(e))
            .listen('.user.joined', (e) => this.userHandler.handleUserJoined(e))
            .listen('.track.new', (e) => {
                this.trackHandler.handleNewTrack(e);
                this.playerHandler.handleNewTrack(e);
            })
            .listen('.track.fastforward', (e) => this.trackHandler.handleFastForward(e))
            .listen('.track.giveup', (e) => {
                this.trackHandler.handleGiveUp(e);
                this.playerHandler.handleGiveUp(e);
            })
            .listen('.track.clues', (e) => {
                this.trackHandler.handleClues(e);
                this.playerHandler.handleClues(e);
            })
            .listen('.track.artwork', (e) => {
                this.trackHandler.handleArtwork(e);
                this.playerHandler.handleArtwork(e);
            })
            .listen('.track.found', (e) => {
                this.trackHandler.handleTrackFound(e);
                this.playerHandler.handleTrackFound(e);
            })
            .listen('.room.notice', ({ message }) => { document.getElementById('status').textContent = message; })
            .listen('.room.settings', (e) => this.settingsHandler.handleSettings(e))
            .listen('.scores.reset', (e) => this.scoreHandler.handleScoresReset(e))
            .listen('.scores.increase', (e) => this.scoreHandler.handleScoreIncrease(e))
            .listen('.line.reactions', (e) => this.reactionHandler.handleReactions(e));

        // Joining the presence channel lists this player for the others, and them for this player.
        window.Echo.join('chatroom')
            .here((players) => this.scoreHandler.handleHere(players))
            .joining((player) => this.scoreHandler.handleJoining(player))
            .leaving((player) => this.scoreHandler.handleLeaving(player));
    }

    setupInputHandler() {
        $('#messageInput').on('keydown', (event) => {
            if (event.key === 'Enter') {
                event.preventDefault();
                this.sendMessage();
            }
        });
    }

    setupButtonHandlers() {
        document.querySelectorAll('.command').forEach(button => {
            button.addEventListener('click', (event) => {
                const command = event.target.getAttribute('data-command');
                if (command) {
                    this.sendMessage(command);
                }
            });
        });
    }

    // The picker and the chips of every chat line send the emoji they show.
    setupReactionHandlers() {
        const messages = document.getElementById('messages');
        // A click on a reaction leaves the focus where it was, such as in the chat input.
        messages.addEventListener('mousedown', (event) => {
            if (event.target.closest('[data-emoji]')) event.preventDefault();
        });
        messages.addEventListener('click', (event) => {
            const button = event.target.closest('[data-emoji]');
            if (button) {
                const line = button.closest('[data-line]');
                this.chatService.react(line.dataset.line, button.dataset.emoji)
                    .catch(error => this.showError(error, 'Could not send your reaction.'));
            }
        });
    }

    sendMessage(message = null) {
        const messageInput = $('#messageInput');
        const messageToSend = message || messageInput.val();

        if (messageToSend) {
            this.chatService.sendMessage(messageToSend)
                .then(() => {
                    if (!message) {
                        if (messageInput.val() === messageToSend) messageInput.val('');
                    }
                    else {
                        $('#messageInput').trigger('focus');
                    }
                })
                .catch(error => this.showError(error, 'Could not send your message.'));
        }
    }

    // Shows why the room refused a request, such as the first validation error.
    showError(error, fallback) {
        const firstError = Object.values(error.responseJSON?.errors ?? {})[0]?.[0];
        document.getElementById('status').textContent = error.status === 429
            ? 'Too many requests. Try again shortly.'
            : firstError ?? `${fallback} Reload the page if your session expired.`;
    }
}

// Initialize the application
const chatApp = new ChatApplication();
chatApp.initialize();

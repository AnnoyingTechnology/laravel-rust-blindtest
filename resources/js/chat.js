import $ from "jquery";
import { MessageHandler } from './handlers/MessageHandler';
import { PlayerHandler } from './handlers/PlayerHandler';
import { PresenceHandler } from './handlers/PresenceHandler';
import { TrackHandler } from './handlers/TrackHandler';
import { UserHandler } from './handlers/UserHandler';
import { ScoreHandler } from './handlers/ScoreHandler';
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
        this.presenceHandler = new PresenceHandler();
        this.userHandler = new UserHandler();
        this.scoreHandler = new ScoreHandler();
        this.chatService = new ChatService();
    }

    initialize() {
        this.setupEventListeners();
        this.setupInputHandler();
        this.setupButtonHandlers();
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
            .listen('.track.clues', (e) => this.trackHandler.handleClues(e))
            .listen('.track.artwork', (e) => {
                this.trackHandler.handleArtwork(e);
                this.playerHandler.handleArtwork(e);
            })
            .listen('.track.found', (e) => {
                this.trackHandler.handleTrackFound(e);
                this.playerHandler.handleTrackFound(e);
            })
            .listen('.room.notice', ({ message }) => { document.getElementById('status').textContent = message; })
            .listen('.scores.reset', (e) => this.scoreHandler.handleScoresReset(e))
            .listen('.scores.increase', (e) => this.scoreHandler.handleScoreIncrease(e));

        // Joining the presence channel lists this player for the others, and them for this player.
        window.Echo.join('chatroom')
            .here((players) => this.presenceHandler.handleHere(players))
            .joining((player) => this.presenceHandler.handleJoining(player))
            .leaving((player) => this.presenceHandler.handleLeaving(player));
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
                .catch(error => {
                    const status = document.getElementById('status');
                    status.textContent = error.status === 429
                        ? 'Too many requests. Try again shortly.'
                        : error.responseJSON?.errors?.message?.[0] ?? 'Could not send your message. Reload the page if your session expired.';
                });
        }
    }
}

// Initialize the application
const chatApp = new ChatApplication();
chatApp.initialize();

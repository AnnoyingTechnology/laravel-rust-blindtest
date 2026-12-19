import $ from 'jquery';

export class ChatService {
    sendMessage(message) {
        return $.ajax({
            type: 'POST',
            url: '/chat/send-message',
            dataType: 'json',
            data: { message }
        });
    }

    // Adds this player's reaction to a chat line, or takes it back.
    react(uuid, emoji) {
        return $.ajax({
            type: 'POST',
            url: '/chat/react',
            dataType: 'json',
            data: { uuid, emoji }
        });
    }
}

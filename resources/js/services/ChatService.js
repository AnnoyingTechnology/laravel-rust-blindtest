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

    // Changes the room's settings for every player. As JSON, an empty list of genres still arrives.
    updateSettings(settings) {
        return $.ajax({
            type: 'POST',
            url: '/chat/settings',
            contentType: 'application/json',
            dataType: 'json',
            data: JSON.stringify(settings)
        });
    }
}

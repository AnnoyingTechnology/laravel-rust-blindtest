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
}

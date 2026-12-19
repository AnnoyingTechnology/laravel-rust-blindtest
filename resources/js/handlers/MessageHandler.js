import { DOMHelper } from '../utils/DOMHelper';

export class MessageHandler {
    handleNewMessage(e) {
        const line = DOMHelper.appendLine(e.uuid, this.createMessageElement(e), 'start');
        line.classList.add('animate__animated', 'animate__fadeIn');
        DOMHelper.scrollToBottom();
    }

    createMessageElement(e) {
        const messageElement = DOMHelper.createElement('div', ['bg-dark', 'p-2', 'rounded'], e.uuid);
        const messageUsername = DOMHelper.createElement('span', ['pe-2'], null, e.username, ['color:'+e.color]);
        const messageContent = DOMHelper.createElement('span', [], null, e.message);

        messageElement.appendChild(messageUsername);
        messageElement.appendChild(messageContent);

        return messageElement;
    }
}

import { DOMHelper } from '../utils/DOMHelper';

export class UserHandler {
    handleUserJoined(e) {
        const infoElement = this.createInfoElement(`${e.username} just joined`);
        DOMHelper.appendLine(e.uuid, infoElement, 'end');
        DOMHelper.scrollToBottom();
    }

    createInfoElement(text) {
        return DOMHelper.createElement('span', ['badge'], null, text);
    }
}

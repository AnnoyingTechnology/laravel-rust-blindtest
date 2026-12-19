export class DOMHelper {
    static createElement(tag, classes = [], id = null, text = null, styles = []) {
        const element = document.createElement(tag);
        if (classes.length) element.classList.add(...classes);
        if (id) element.id = id;
        if (text) element.innerText = text;
        if (styles.length) {
            styles.forEach(style => {
                const [property, value] = style.split(':');
                element.style[property.trim()] = value.trim();
            });
        }
        return element;
    }

    // Adds a line to the chat log: player messages on the left (align 'start'), room events on the
    // right ('end'). Beside the content, a picker shows on hover and keyboard focus; under it, the
    // reactions so far. The server's uuid tells every browser which line a reaction is for.
    static appendLine(uuid, content, align) {
        const line = DOMHelper.createElement('div', ['chat-line', 'd-flex', 'flex-column', `align-items-${align}`, 'mb-2']);
        line.dataset.line = uuid;
        line.tabIndex = 0;

        const picker = document.getElementById('reactionPicker').content.firstElementChild.cloneNode(true);
        const body = DOMHelper.createElement('div', ['d-flex', 'align-items-center', 'gap-2']);
        if (align === 'start') {
            body.append(content, picker);
        } else {
            body.append(picker, content);
        }

        line.append(body, DOMHelper.createElement('div', ['reactions']));
        DOMHelper.appendToMessages(line);
        return line;
    }

    static appendToMessages(element) {
        document.getElementById('messages').appendChild(element);
    }

    static isScrolledToBottom() {
        const messages = document.getElementById('messages');
        return Math.abs(messages.scrollHeight - messages.clientHeight - messages.scrollTop) < 1;
    }

    static scrollToBottom() {
        $('#messages').scrollTop($('#messages')[0].scrollHeight);
    }
}

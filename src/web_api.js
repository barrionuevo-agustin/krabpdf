(host => {
    'use strict';

    const ids = new WeakMap();
    const elements = new Map();
    const invoke = (op, id = 0, arg = '', extra = '') => host(op, id, String(arg), String(extra));
    const callbacks = { DOMContentLoaded: new Set(), load: new Set() };

    function wrap(id) {
        if (id == null) return null;
        if (!elements.has(id)) elements.set(id, new Element(id));
        return elements.get(id);
    }

    function elementId(element) {
        const id = ids.get(element);
        if (id === undefined) throw new TypeError('Expected an HTML element');
        return id;
    }

    class Element {
        constructor(id) {
            ids.set(this, id);
            const readClasses = () => new Set((this.getAttribute('class') || '').split(/[\t\n\f\r ]+/).filter(Boolean));
            const updateClasses = (tokens, add) => {
                const classes = readClasses();
                for (const token of tokens.map(String)) {
                    if (!token.length || /[\t\n\f\r ]/.test(token)) throw new TypeError('Invalid class token');
                    if (add) classes.add(token);
                    else classes.delete(token);
                }
                this.setAttribute('class', [...classes].join(' '));
            };
            this.classList = Object.freeze({
                add: (...tokens) => updateClasses(tokens, true),
                remove: (...tokens) => updateClasses(tokens, false),
                contains: token => readClasses().has(String(token)),
            });
            const setProperty = (property, value) => invoke('style', id, property, value);
            this.style = new Proxy({ setProperty }, {
                set(_, property, value) {
                    const cssName = String(property).replace(/[A-Z]/g, match => '-' + match.toLowerCase());
                    setProperty(cssName, value);
                    return true;
                },
            });
        }

        get id() { return this.getAttribute('id') || ''; }
        set id(value) { this.setAttribute('id', value); }
        get className() { return this.getAttribute('class') || ''; }
        set className(value) { this.setAttribute('class', value); }
        get textContent() { return invoke('text', elementId(this)); }
        set textContent(value) { invoke('setText', elementId(this), value ?? ''); }
        set innerHTML(value) { invoke('setHtml', elementId(this), value ?? ''); }
        get offsetWidth() { return invoke('width', elementId(this)); }
        get offsetHeight() { return invoke('height', elementId(this)); }
        getAttribute(name) { return invoke('get', elementId(this), String(name).toLowerCase()) ?? null; }
        setAttribute(name, value) { invoke('set', elementId(this), String(name).toLowerCase(), value); }
        appendChild(child) { invoke('append', elementId(this), elementId(child)); return child; }
        removeChild(child) { invoke('remove', elementId(this), elementId(child)); return child; }
        cloneNode(deep = false) { return wrap(invoke('clone', elementId(this), deep ? 'deep' : 'shallow')); }
    }

    const addEventListener = (name, listener) => {
        if (Object.hasOwn(callbacks, name) && typeof listener === 'function') callbacks[name].add(listener);
    };
    const document = {
        createElement: name => wrap(invoke('create', 0, name)),
        getElementById: id => wrap(invoke('byId', 0, id)),
        querySelector: selector => wrap(invoke('query', 0, selector)),
        get body() { return this.querySelector('body'); },
        get documentElement() { return this.querySelector('html'); },
        addEventListener,
    };

    globalThis.document = document;
    globalThis.window = globalThis;
    globalThis.addEventListener = addEventListener;

    return () => {
        for (const listener of callbacks.DOMContentLoaded) listener.call(document);
        if (typeof globalThis.onload === 'function') globalThis.onload();
        for (const listener of callbacks.load) listener.call(globalThis);
    };
})

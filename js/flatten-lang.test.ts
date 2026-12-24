import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { cpSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { flatten } from './flatten-lang.mjs';

test('the English text becomes the key, and English needs no file for it', () => {
    const { files, keys } = flatten({
        en: new Map([['app.title', 'Notes']]),
        de: new Map([['app.title', 'Notizen']]),
    });

    assert.deepEqual(files, { en: {}, de: { Notes: 'Notizen' } });
    assert.deepEqual(keys, { 'app.title': 'Notes' });
});

test('a plural text goes by its plural, and exact numbers stay in the English file', () => {
    const english = { '=0': 'No roles', one: ':count role', other: ':count roles' };
    const german = { one: ':count Rolle', other: ':count Rollen' };

    const { files, keys } = flatten({ en: new Map([['app.roles', english]]), de: new Map([['app.roles', german]]) });

    assert.deepEqual(files, { en: { ':count roles': english }, de: { ':count roles': german } });
    assert.deepEqual(keys, { 'app.roles': { one: ':count role', other: ':count roles' } });
});

test('one English text with two translations keeps the second under its old key', () => {
    const { files, keys } = flatten({
        en: new Map([
            ['notes.open', 'Open'],
            ['menu.open', 'Open'],
            ['door.open', 'Open'],
        ]),
        de: new Map([
            ['notes.open', 'Öffnen'],
            ['menu.open', 'Öffnen'],
            ['door.open', 'Offen'],
        ]),
    });

    assert.deepEqual(files, { en: { 'door.open': 'Open' }, de: { Open: 'Öffnen', 'door.open': 'Offen' } });
    assert.deepEqual(keys, { 'notes.open': 'Open', 'menu.open': 'Open', 'door.open': 'door.open' });
});

test('the name of a field goes by the label Laravel makes of it', () => {
    const key = 'validation.attributes.email_address';

    const { files } = flatten({ en: new Map([[key, 'e-mail']]), de: new Map([[key, 'E-Mail-Adresse']]) });

    assert.deepEqual(files, { en: { 'email address': 'e-mail' }, de: { 'email address': 'E-Mail-Adresse' } });
});

test('a key without an English text is named and stays behind', () => {
    const { files, behind } = flatten({ en: new Map(), de: new Map([['validation.required', ':attribute fehlt.']]) });

    assert.deepEqual(files, { en: {}, de: {} });
    assert.deepEqual(behind, ['de: validation.required']);
});

test('the script moves groups and text sets, and what a file has already wins', () => {
    const project = mkdtempSync(join(tmpdir(), 'flatten-lang-'));
    try {
        cpSync(new URL('../tests/fixtures/grouped/lang', import.meta.url), join(project, 'lang'), { recursive: true });
        execFileSync('node', [fileURLToPath(new URL('./flatten-lang.mjs', import.meta.url)), join(project, 'lang')]);
        const read = (path: string) => JSON.parse(readFileSync(join(project, path), 'utf8'));

        const german = read('lang/de.json');
        assert.equal(german.Contact, 'Kontakt');
        assert.equal(german.Dashboard, 'Übersicht');
        assert.equal(german[':count roles'].one, ':count Rolle');
        assert.equal(read('lang/notes/de.json').Note, 'Notiz');
        assert.equal(read('lang-keys.json')['messages.menu.home'], 'Home');
    } finally {
        rmSync(project, { recursive: true });
    }
});

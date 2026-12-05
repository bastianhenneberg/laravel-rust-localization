import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import { choose } from './choose.ts';

type Case = { locale: string; count: number; form: string };

const { cases } = JSON.parse(
    readFileSync(new URL('../tests/fixtures/plural-cases.json', import.meta.url), 'utf8'),
) as { cases: Case[] };

test('the browser takes the same form as the server for every shared case', () => {
    const everyForm = { zero: 'zero', one: 'one', two: 'two', few: 'few', many: 'many', other: 'other' };

    for (const { locale, count, form } of cases) {
        assert.equal(choose(everyForm, count, locale), form, `${locale} ${count}`);
    }
});

test('an exact number wins, and a plain text is the same for every number', () => {
    const roles = { '=0': 'Keine Rollen', one: ':count Rolle', other: ':count Rollen' };

    assert.equal(choose(roles, 0, 'de'), 'Keine Rollen');
    assert.equal(choose(roles, 1, 'de'), ':count Rolle');
    assert.equal(choose(roles, 2, 'de'), ':count Rollen');
    assert.equal(choose(':count 件', 3, 'ja'), ':count 件');
});

test('a message from a fallback language is chosen by that language, as on the server', () => {
    const english = { '@locale': 'en', one: ':count thing', other: ':count things' };

    // French and Russian call 0 and 21 `one`; English calls them `other`.
    assert.equal(choose(english, 0, 'fr'), ':count things');
    assert.equal(choose(english, 21, 'ru'), ':count things');
    assert.equal(choose(english, 1, 'fr'), ':count thing');
});

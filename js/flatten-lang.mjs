#!/usr/bin/env node
/**
 * Moves an application's translation groups, `lang/<locale>/<group>.json`, into the files Laravel for Rust reads
 * itself: `lang/<locale>.json`, by the English text. A text set, `lang/<locale>/<set>/`, goes to `lang/<set>/`.
 *
 *     node flatten-lang.mjs [lang]
 *
 * It also writes `lang-keys.json` beside the directory: each old key with the English text that replaces it in the
 * code, or `{ "one", "other" }` for a text that depends on a number. The groups stay; delete them once no code uses
 * their keys.
 */
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const FORM = /^(zero|one|two|few|many|other|=.+)$/;

const isObject = (value) => typeof value === 'object' && value !== null;
const isPlural = (value) =>
    isObject(value) && Object.keys(value).length > 0 && Object.keys(value).every((name) => FORM.test(name));
const same = (one, other) => JSON.stringify(one) === JSON.stringify(other);
const readJson = (path) => JSON.parse(readFileSync(path, 'utf8'));

/** The texts of a group under dotted keys. */
function dotted(group, prefix) {
    return Object.entries(group).flatMap(([name, value]) => {
        const key = `${prefix}.${name}`;

        return isObject(value) && !isPlural(value) ? dotted(value, key) : [[key, value]];
    });
}

function groupsIn(folder) {
    if (!existsSync(folder)) {
        return new Map();
    }
    const files = readdirSync(folder, { withFileTypes: true }).filter(
        (file) => file.isFile() && file.name.endsWith('.json'),
    );

    return new Map(files.flatMap((file) => dotted(readJson(join(folder, file.name)), basename(file.name, '.json'))));
}

/** The label Laravel makes of a field, such as `first name` for `first_name`. */
const labelOf = (key) => key.replace(/^validation\.attributes\./, '').split('.').pop().replaceAll('_', ' ');

/**
 * Flattens the groups of every locale, given as `{ en: Map, de: Map }`: the new files, the English text for each old
 * key, and the keys English has no text for, which stay behind.
 */
export function flatten(locales) {
    const english = locales.en ?? new Map();
    const others = Object.keys(locales).filter((locale) => locale !== 'en');
    const files = Object.fromEntries(Object.keys(locales).map((locale) => [locale, {}]));
    const keys = {};
    const taken = new Map();

    for (const [key, text] of english) {
        const isLabel = key.startsWith('validation.attributes.');
        const plain = isLabel ? labelOf(key) : isPlural(text) ? text.other : text;
        const translations = others.map((locale) => locales[locale].get(key));
        // The same English text with two translations can't share a key: the later one keeps its old key.
        const shared = taken.has(plain) && !same(taken.get(plain), translations);
        const target = shared ? key : plain;
        if (!shared) {
            taken.set(plain, translations);
        }

        keys[key] = shared ? key : isPlural(text) ? { one: text.one ?? text.other, other: text.other } : plain;
        others.forEach((locale, index) => {
            if (translations[index] !== undefined) {
                files[locale][target] = translations[index];
            }
        });
        // The code holds the English text, so its own file needs only what the code doesn't say.
        const hasExactForms = isPlural(text) && Object.keys(text).some((name) => name.startsWith('='));
        if (shared || hasExactForms || (isLabel && text !== plain)) {
            files.en[target] = text;
        }
    }
    const behind = others.flatMap((locale) =>
        [...locales[locale].keys()].filter((key) => !english.has(key)).map((key) => `${locale}: ${key}`),
    );

    return { files, keys, behind };
}

function write(directory, files) {
    mkdirSync(directory, { recursive: true });
    for (const [locale, texts] of Object.entries(files)) {
        const path = join(directory, `${locale}.json`);
        const merged = { ...texts, ...(existsSync(path) ? readJson(path) : {}) };
        const sorted = Object.fromEntries(Object.entries(merged).sort(([one], [other]) => (one < other ? -1 : 1)));
        writeFileSync(path, `${JSON.stringify(sorted, null, 4)}\n`);
    }
}

function main(lang) {
    const folders = readdirSync(lang, { withFileTypes: true }).filter((entry) => entry.isDirectory());
    const locales = folders.map((folder) => folder.name).filter((name) => /^[a-z]{2,3}([-_][A-Za-z0-9]+)*$/.test(name));
    if (!locales.includes('en')) {
        throw new Error(`${lang}/en has the English texts the new files go by, and doesn't exist`);
    }
    const sets = new Set(
        locales.flatMap((locale) =>
            readdirSync(join(lang, locale), { withFileTypes: true })
                .filter((entry) => entry.isDirectory())
                .map((entry) => entry.name),
        ),
    );

    const allKeys = {};
    for (const set of ['', ...sets]) {
        const groups = Object.fromEntries(locales.map((locale) => [locale, groupsIn(join(lang, locale, set))]));
        const { files, keys, behind } = flatten(groups);
        write(join(lang, set), files);
        Object.assign(allKeys, keys);
        behind.forEach((key) => console.warn(`no English text, left behind: ${set ? `${set}/` : ''}${key}`));
    }
    const list = join(dirname(resolve(lang)), 'lang-keys.json');
    writeFileSync(list, `${JSON.stringify(allKeys, null, 4)}\n`);
    console.log(`${Object.keys(allKeys).length} texts moved; ${list} says what replaces each key`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
    main(process.argv[2] ?? 'lang');
}

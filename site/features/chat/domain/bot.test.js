import assert from 'node:assert/strict';
import test from 'node:test';
import { COMMANDS, createBot, detectLanguage, parseRange } from './bot.js';
import { texts } from './bot-texts.js';

test('every command answers in every bot language without empty texts', () => {
  for (const profileLanguage of Object.keys(texts)) {
    const bot = createBot({ profileLanguage });
    for (const command of COMMANDS) {
      const { html } = bot.send(command);
      assert.ok(html.length > 5, command);
      assert.doesNotMatch(html, /undefined|null/, command);
    }
  }
});

test('a regional code uses its language and an unknown one gets English', () => {
  assert.equal(detectLanguage('de'), 'en');
  assert.ok(createBot({ profileLanguage: 'zh-hans' }).send('/info_user').html.includes(texts.zh.user_info_title));
});

test('a range accepts three separators and rejects the rest', () => {
  for (const text of ['1 100', '1-100', '1,100']) assert.deepEqual(parseRange(text), [1n, 100n]);
  assert.deepEqual(parseRange('-10 10'), [-10n, 10n]);
  for (const text of ['', '5', 'a b', '1 99999999999999999999']) assert.equal(parseRange(text), null);
});

test('the bot waits for a range until it gets a valid one', () => {
  const bot = createBot({ profileLanguage: 'en', random: () => 0.999 });
  bot.send('/random_number');
  assert.equal(bot.send('hello').html, texts.en.random_number_error_format);
  assert.equal(bot.send('9 1').html, texts.en.random_number_error_range);
  assert.equal(bot.send('1 100').answer, '100');
  assert.match(bot.send('hello').html, /hello/);
});

test('a list item is escaped in the reply', () => {
  const bot = createBot({ profileLanguage: 'en', random: () => 0 });
  bot.send('/random_choice');
  assert.match(bot.send('<img>, tea').html, /&lt;img&gt;/);
});

test('a chosen language is used for the next replies', () => {
  const bot = createBot({ profileLanguage: 'en' });
  bot.chooseLanguage('ko');
  assert.equal(bot.send('/language').html, texts.ko.select_language);
});

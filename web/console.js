// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

// The console of Flipstim. The server writes every page whole: without this script, each
// destination of the console is a link to its page. With it:
// - ⌘K or Ctrl K opens the console from any page: the home page of the language of the page, at
//   #console, where the Console link of the header leads;
// - on the home page, the field filters the destinations, and a destination opens its panel
//   beside the console instead of leaving the page. A click with a modifier still opens the page;
// - the animations of the frame run, and the button of the system bar stops them.
'use strict';

(() => {
  const field = document.getElementById('console-q');
  const consoleLink = document.querySelector('a.raccourci');

  document.addEventListener('keydown', (event) => {
    const shortcut = (event.metaKey || event.ctrlKey) && !event.altKey && !event.shiftKey;
    if (!shortcut || event.key.toLowerCase() !== 'k') return;
    event.preventDefault();
    if (field) {
      field.focus();
      field.select();
    } else if (consoleLink) {
      window.location.assign(consoleLink.href);
    }
  });

  // The animations of the frame (the ticker, the lights, the sweep of the output) run only under
  // html.anime, so they never run without this script, and the button of the system bar stops
  // and starts them on every page. They start unless the system asks for less motion; the
  // choice of the visitor wins, kept for the next pages.
  const root = document.documentElement;
  const motion = document.getElementById('mouvement');
  const MOTION_KEY = 'flipstim-animations';
  const remembered = () => {
    try {
      return window.localStorage.getItem(MOTION_KEY);
    } catch {
      return null;
    }
  };
  const animate = (on) => {
    root.classList.toggle('anime', on);
    if (motion) motion.setAttribute('aria-pressed', String(on));
  };
  const choice = remembered();
  animate(choice === null ? !window.matchMedia('(prefers-reduced-motion: reduce)').matches : choice === 'on');
  if (motion) {
    motion.hidden = false;
    motion.addEventListener('click', () => {
      const on = !root.classList.contains('anime');
      animate(on);
      try {
        window.localStorage.setItem(MOTION_KEY, on ? 'on' : 'off');
      } catch {
        // Storage refused (private browsing): the choice holds for this page only.
      }
    });
  }

  if (!field) return;

  const console_ = document.getElementById('console');
  const links = Array.from(console_.querySelectorAll('a[data-panel]'));
  const panels = Array.from(document.querySelectorAll('.panneau[data-panel]'));
  const empty = console_.querySelector('[data-empty]');

  // What needs this script stays hidden without it: the field and the tip.
  for (const element of console_.querySelectorAll('[data-js]')) element.hidden = false;

  // Lower case, without accents: « studio » finds « Studio », « ecrit » finds « Écrit ».
  const normalize = (text) => text.toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '').trim();

  const open = (id) => {
    for (const panel of panels) panel.hidden = panel.dataset.panel !== id;
    for (const link of links) {
      if (link.dataset.panel === id) link.setAttribute('aria-current', 'true');
      else link.removeAttribute('aria-current');
    }
  };

  const visible = () => links.filter((link) => !link.parentElement.hidden);

  for (const link of links) {
    link.addEventListener('click', (event) => {
      if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      open(link.dataset.panel);
    });
  }

  field.addEventListener('input', () => {
    const query = normalize(field.value);
    for (const link of links) link.parentElement.hidden = query !== '' && !normalize(link.textContent).includes(query);
    empty.hidden = visible().length !== 0;
  });

  field.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      const first = visible()[0];
      if (!first) return;
      event.preventDefault();
      open(first.dataset.panel);
      first.focus();
    } else if (event.key === 'Escape' && field.value !== '') {
      field.value = '';
      field.dispatchEvent(new Event('input'));
    }
  });

  // Coming from ⌘K on another page, or from the Console link, the field takes the focus. Once
  // the page has loaded, the browser moves the focus to the target of the fragment #console:
  // the box of the console, which may hold it (tabindex="-1") so the focus is not cleared. The
  // box hands it to the field.
  console_.addEventListener('focus', () => field.focus());
  if (window.location.hash === '#console') field.focus();
})();

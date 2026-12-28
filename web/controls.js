// Bind virtual controls to the same inputs as the keyboard. Each layout
// lists the bottom, left and top face buttons, in that order.
const layouts = {
  demo: [['Return to menu', 'Enter']],
  launcher: [['Play', 'Enter'], ['About', 'ContextMenu']],
  about: [['Next', 'ArrowRight'], ['Section', 'Tab'], ['Privacy', 'KeyP']],
  over: [['Retry', 'Enter']],
  scores: [['OK', 'Enter']],
  cards: [['Select', 'Click'], ['Draw', 'Space'], ['Undo', 'KeyZ']],
  garage: [['Ready', 'Space']],
  race: [['Start', 'Space']],
  driving: [['Jump', 'Space'], ['Brake', 'ArrowDown']],
  resume: [['Select', 'Enter']],
  paused: [['Select', 'Enter']],
  'board-paused': [['Select', 'Enter']],
  shooter: [['Fire', 'Space']],
  climb: [['Jump', 'Space']],
  crossing: [['Start', 'Space']],
  siege: [['Fire', 'Space']],
  'siege-steer': [['Fire', 'Space']],
  volt: [['Right', 'Space'], ['Left', 'KeyZ'], ['Pulse', 'KeyC']],
  tables: [['Choose', 'Space']],
  pinball: [['Launch', 'Space'], ['Left', 'ShiftLeft'], ['Right', 'ShiftRight']],
  prism: [['Serve', 'Space']],
  flux: [['Draw', 'Space']],
  marble: [['Brake', 'Space']],
  flight: [['Fire', 'Space'], ['Boost', 'ArrowUp']],
  coil: [['Boost', 'Space']],
  golf: [['Putt', 'Space'], ['View', 'KeyV']],
  'golf-menu': [['Select', 'Space']],
  reef: [['Reveal', 'Space'], ['Flag', 'KeyF']],
};
const preference = 'tinyarcade:joystick';
const clamp = (x, min, max) => Math.max(min, Math.min(max, x));

export function installControls(canvas, setInputDevices, rallyDevices, prismSlider, prismPosition) {
  const controls = document.querySelector('#controls');
  const settings = document.querySelector('#settings');
  const dialog = document.querySelector('#controller-settings');
  const toggle = document.querySelector('#show-pad');
  const status = document.querySelector('#connection');
  const pad = document.querySelector('#pad');
  const stick = document.querySelector('#stick');
  const paddle = document.querySelector('#paddle');
  const knob = stick.querySelector('span');
  const cursor = document.querySelector('#pad-cursor');
  const buttons = ['main', 'second', 'third', 'back'].map(name =>
    document.querySelector('[data-action="' + name + '"]'));
  // iPadOS can request desktop sites and identify itself as a Mac.
  // A touchscreen alone also matches Windows laptops and Chromebooks.
  const mobile = navigator.userAgentData?.mobile ||
    /Android|iPhone|iPad|iPod|Mobile/i.test(navigator.userAgent) ||
    (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
  const mobileTouch = mobile && navigator.maxTouchPoints > 0;
  let keyboard = !mobile;
  window.addEventListener('keydown', e => { if (e.isTrusted) keyboard = true; });
  toggle.parentElement.hidden = !mobile;
  toggle.checked = mobile;
  try {
    toggle.checked = mobile && localStorage.getItem(preference) !== 'off';
  } catch {}
  canvas.focus({preventScroll:true});
  let mode, codes, mapping;
  let connected = '';
  let unavailable = !navigator.getGamepads;
  let stickId, originX, originY, radius, stickX = 0, stickY = 0, cursorX = .5, cursorY = .5;
  let paddleId, paddleValue;
  let previous = 0, waitForRelease = false;
  const sources = new Map();
  let held = new Set();

  function display() {
    setInputDevices(!!connected, mobileTouch);
    canvas.setAttribute('aria-label', mode !== 'launcher' ? 'Tiny Arcade' :
      connected ? 'Tiny Arcade. Choose with the stick or D-pad and press A to play.' :
      mobileTouch ? 'Tiny Arcade. Tap a game to play.' :
      'Tiny Arcade. Choose with the arrow keys and press Enter to play.');
    controls.hidden = !mobile && !connected;
    pad.hidden = !mobile || !toggle.checked ||
      (['garage','driving','resume','race'].includes(mode) && canvas.dataset.rallyTouch === 'off') ||
      ['demo', 'launcher', 'about', 'cards', 'reef', 'golf', 'golf-menu', 'tables',
       'board-paused', 'paused', 'resume', 'scores', 'over'].includes(mode);
    controls.classList.toggle('compact', pad.hidden);
    document.body.classList.toggle('pad-on', !pad.hidden);
    document.body.classList.toggle('paddle-on', !pad.hidden && mode === 'prism');
    document.querySelector('#bindings').hidden = !connected;
    settings.classList.toggle('connected', !!connected);
    status.textContent = connected ? 'Connected · ' + connected :
      unavailable ? 'Gamepad input is unavailable in this browser.' : 'No controller detected';
  }

  function point() {
    const box = canvas.getBoundingClientRect();
    const clientX = box.left + cursorX * box.width;
    const clientY = box.top + cursorY * box.height;
    cursor.style.left = clientX + 'px';
    cursor.style.top = clientY + 'px';
    cursor.hidden = false;
    return {clientX, clientY};
  }

  function send(code, down) {
    if (code === 'Click') {
      canvas.dispatchEvent(new PointerEvent(down ? 'pointerdown' : 'pointerup', {
        ...point(), pointerType: 'touch', pointerId: 100000, buttons: down ? 1 : 0,
      }));
      return;
    }
    const touchDrive = ['garage','driving'].includes(mode) && (code.startsWith('Arrow') || code === 'Space');
    const key = code === 'ContextMenu' || touchDrive ? 'Unidentified' :
      code === 'Space' ? ' ' : code.startsWith('Key') ? code.slice(3).toLowerCase() : code;
    canvas.dispatchEvent(new KeyboardEvent(down ? 'keydown' : 'keyup',
      {code, key, bubbles: true, cancelable: true}));
  }

  // Releasing one finger must not cancel another finger or controller
  // holding the same direction.
  function setInput(source, keys) {
    if (!keys.length && !sources.has(source) && !held.size) return;
    if (keys.length) sources.set(source, keys);
    else sources.delete(source);
    const next = new Set(Array.from(sources.values()).flat());
    if (held.size === next.size && [...held].every(code => next.has(code))) return;
    for (const code of held) if (!next.has(code)) send(code, false);
    for (const code of next) if (!held.has(code)) send(code, true);
    held = next;
    buttons.forEach((button, i) => button.classList.toggle('held', held.has(codes[i])));
  }

  function reset() {
    sources.clear();
    setInput('stick', []);
    for (const lever of stick.querySelectorAll('.tread')) {
      lever.style.removeProperty('--travel');
      if (lever.pointer !== undefined && lever.hasPointerCapture(lever.pointer)) lever.releasePointerCapture(lever.pointer);
      lever.pointer = undefined;
    }
    paddleId = undefined;
    stickId = undefined;
    stickX = stickY = 0;
    knob.style.transform = '';
    cursor.hidden = true;
    waitForRelease = true;
  }

  function layout() {
    const name = canvas.dataset.controls || 'launcher';
    const back = name === 'garage' || name === 'race';
    buttons[3].hidden = !back && !canvas.hasAttribute('data-can-pause');
    if (name === mode) { display(); return; }
    if (mode) reset();
    mode = name;
    display();
    const actions = layouts[mode];
    codes = actions.map(action => action[1]);
    // Escape also exits from ready screens. Only Back should ever send it.
    codes[3] = back ? 'Escape' : 'KeyP';
    const start = ['launcher','resume','race'].includes(mode) ? 'Enter' :
      ['cards','about','scores'].includes(mode) ? 'Escape' : 'KeyP';
    // Standard gamepad order: A/B/X/Y, shoulders, triggers, Select, Start.
    const hasScores = ['over', 'shooter', 'climb', 'crossing', 'prism', 'pinball', 'tables', 'siege', 'siege-steer', 'volt', 'flight', 'flux', 'marble', 'coil', 'cards'].includes(mode);
    const select = hasScores ? 'KeyL' : undefined;
    mapping = [codes[0], 'Escape', codes[1], codes[2], codes[1], codes[0],
      codes[1], codes[0], select, start];
    if (mode === 'siege' || mode === 'siege-steer' || mode === 'over') mapping[3] = 'KeyC';
    pad.dataset.layout = mode;
    if (mode === 'prism') showPaddle(.5);
    stick.classList.toggle('twin', mode === 'siege');
    stick.setAttribute('aria-label', mode === 'siege' ? 'Independent tank treads' : mode === 'flight' ? 'Rotate' : 'Joystick');
    if (mode === 'pinball') mapping[5] = mapping[7] = codes[2];
    buttons.forEach((button, i) => {
      // Puddle Dash uses the on-canvas Start button and only needs movement during play.
      if (i < 3) button.hidden = !codes[i] || (mode === 'crossing' && i === 0);
      button.textContent = i < 3 ? actions[i]?.[0] : back ? 'Back' : 'Pause';
    });
    buttons[0].classList.toggle('solo', actions.length === 1);
    document.querySelector('#bindings').textContent = mode === 'flight' ?
      'Left stick / D-pad · Turn, thrust and brake    A · Fire    Start · Pause' :
      mode === 'siege' || mode === 'siege-steer' ?
      (mode === 'siege' ? 'Both sticks · Independent treads' : 'Left stick or D-pad · Drive and turn') +
      '\nA / RT · Fire    Y · Change controls before starting\nStart · Pause' :
      mode === 'driving' ?
      (canvas.dataset.rallyTouch === 'on' ? 'Point to drive · Brake into a bend to drift · Release on mint for a boost' :
        'Left stick / D-pad · Steer    RT / RB / A · Gas    LT / LB / B · Brake\nX / Y · Jump    Start · Pause') :
      mode === 'garage' ?
      '← / → · Car     ↑ / ↓ · Players\nA · Ready     B · Back     X · Rivals     Y · Devices\nShoulders · Course    Select · All courses' : actions.map(([name], i) =>
      ['A', 'X', 'Y'][i] + ' · ' + name).join('    ') + '\nB · Back    Start · Pause / resume';
  }
  layout();
  new MutationObserver(layout).observe(canvas, {attributes:true, attributeFilter:['data-controls','data-rally-touch','data-can-pause']});

  // The SVG and game share a 1200 by 800 coordinate system. Keep the
  // fingertip on the projected pull even when the camera moves.
  const hint = document.querySelector('#putt-hint');
  function placeHint() {
    if (!canvas.dataset.golfHint) return;
    const [x, y, dx, dy] = canvas.dataset.golfHint.split(' ').map(Number);
    hint.firstElementChild.setAttribute('transform', 'translate(' + x + ' ' + y + ')');
    hint.style.setProperty('--pull-x', dx + 'px');
    hint.style.setProperty('--pull-y', dy + 'px');
    const distance = Math.hypot(dx, dy);
    const start = Math.min(23 / distance, 1);
    for (const path of hint.querySelectorAll('.pull-trail path')) {
      path.setAttribute('d', 'M' + dx * start + ' ' + dy * start + 'L' + dx + ' ' + dy);
    }
    const above = y > 188 && dy > -30;
    const labelX = above ? 0 : (dx < 0 ? 135 : -135);
    hint.querySelector('.putt-label').setAttribute('transform',
      'translate(' + (clamp(x + labelX, 88, 1112) - x) + ' ' + (above ? -70 : 0) + ')');
    // Angle the wrist away from the lower HUD. On horizontal pulls, keep
    // it upright so the knuckles don't cross back over the ball.
    const tilt = x + dx > 1090 ? 50 : y + dy > 600 ? -44 : -16;
    hint.querySelector('.glove').setAttribute('transform',
      'rotate(' + tilt + ') translate(0 19) scale(.8)');
  }
  new MutationObserver(placeHint).observe(canvas, {attributes:true, attributeFilter:['data-golf-hint']});
  placeHint();

  function openSettings() {
    reset();
    dialog.showModal();
  }
  settings.addEventListener('click', openSettings);
  toggle.addEventListener('change', () => {
    try { localStorage.setItem(preference, toggle.checked ? 'on' : 'off'); } catch {}
    display();
  });
  dialog.addEventListener('close', () => { reset(); canvas.focus(); });
  // Android Back follows the game's Escape handling, including pause menus.
  window.addEventListener('arcade-back', event => {
    if (dialog.open) {
      dialog.close();
    } else if (mode !== 'launcher') {
      reset();
      send('Escape', true);
      send('Escape', false);
    } else {
      return;
    }
    event.preventDefault();
  });
  controls.addEventListener('contextmenu', event => event.preventDefault());
  canvas.addEventListener('pointerdown', e => { if (e.isTrusted) cursor.hidden = true; });
  window.addEventListener('blur', reset);
  window.addEventListener('pagehide', reset);
  window.addEventListener('resize', reset);
  document.addEventListener('visibilitychange', reset);

  function capture(element, event) {
    event.preventDefault();
    canvas.focus({preventScroll:true});
    element.setPointerCapture(event.pointerId);
  }

  function bindButton(button, code) {
    button.addEventListener('pointerdown', e => {
      capture(button, e);
      setInput(e.pointerId, [code()]);
    });
    button.addEventListener('lostpointercapture', e => setInput(e.pointerId, []));
    button.addEventListener('click', e => {
      if (e.detail === 0 && !e.pointerType && code()) {
        canvas.focus();
        send(code(), true);
        send(code(), false);
      }
    });
  }
  buttons.forEach((button, i) => bindButton(button, () => codes[i]));

  for (const [symbol, direction] of [['←', 'Left'], ['→', 'Right']]) {
    const turn = document.createElement('button');
    turn.className = 'turn';
    turn.setAttribute('aria-label', 'Rotate ' + direction.toLowerCase());
    turn.textContent = symbol;
    bindButton(turn, () => 'Arrow' + direction);
    stick.append(turn);
  }

  function showPaddle(value) {
    value = Math.round(clamp(value, 0, 1) * 1000) / 1000;
    if (value === paddleValue) return;
    paddleValue = value;
    paddle.style.setProperty('--position', value * 100 + '%');
    paddle.setAttribute('aria-valuenow', Math.round(value * 100));
  }
  function slidePaddle(e) {
    if (e.pointerId !== paddleId) return;
    const box = paddle.getBoundingClientRect();
    const value = clamp((e.clientX - box.left) / box.width, 0, 1);
    showPaddle(value);
    prismSlider(value);
  }
  paddle.addEventListener('pointerdown', e => {
    if (paddleId !== undefined) return;
    capture(paddle, e);
    paddleId = e.pointerId;
    slidePaddle(e);
  });
  paddle.addEventListener('pointermove', slidePaddle);
  paddle.addEventListener('lostpointercapture', e => {
    if (paddleId === e.pointerId) paddleId = undefined;
  });

  const stickThreshold = .10;
  function directions(x, y, deadZone = stickThreshold) {
    if (mode === 'cards' || Math.hypot(x,y) < deadZone) return [];
    const keys = [];
    const cardinal = ['launcher','about','scores','reef','flux','coil','crossing','paused','board-paused','over'].includes(mode);
    const threshold = cardinal ? 1 : .45;
    if (Math.abs(x) >= Math.abs(y) * threshold) keys.push(x < 0 ? 'ArrowLeft' : 'ArrowRight');
    if (Math.abs(y) > Math.abs(x) * threshold) keys.push(y < 0 ? 'ArrowUp' : 'ArrowDown');
    return keys;
  }

  function move(e) {
    if (e.pointerId !== stickId) return;
    const dx = e.clientX - originX;
    const dy = e.clientY - originY;
    const distance = Math.max(radius, Math.hypot(dx,dy));
    // Keep the logical center within one throw, even on long swipes.
    // The visible base stays put so it never covers the playfield.
    if (distance > radius) {
      originX = e.clientX - dx * radius / distance;
      originY = e.clientY - dy * radius / distance;
    }
    stickX = dx / distance;
    stickY = dy / distance;
    knob.style.transform = 'translate(' + stickX * radius + 'px,' + stickY * radius + 'px)';
    // Start at 10% of travel, then allow a little jitter before stopping.
    const deadZone = sources.has('stick') ? .06 : stickThreshold;
    if (mode !== 'driving') setInput('stick', directions(stickX, stickY, deadZone));
  }
  // Separate captures let each finger reverse or release its tread independently.
  for (const [label, forward, reverse] of [['L', 'KeyW', 'KeyS'], ['R', 'KeyI', 'KeyK']]) {
    const lever = document.createElement('div');
    lever.className = 'tread';
    lever.textContent = label;
    stick.append(lever);
    function slide(e) {
      if (e.pointerId !== lever.pointer) return;
      const box = lever.getBoundingClientRect();
      const y = clamp((e.clientY - box.top) / box.height * 2 - 1, -1, 1);
      lever.style.setProperty('--travel', y * box.height * .29 + 'px');
      setInput(e.pointerId, Math.abs(y) < .2 ? [] : [y < 0 ? forward : reverse]);
    }
    lever.addEventListener('pointerdown', e => {
      if (lever.pointer !== undefined) return;
      capture(lever, e);
      lever.pointer = e.pointerId;
      slide(e);
    });
    lever.addEventListener('pointermove', slide);
    lever.addEventListener('lostpointercapture', e => {
      if (e.pointerId !== lever.pointer) return;
      lever.pointer = undefined;
      lever.style.removeProperty('--travel');
      setInput(e.pointerId, []);
    });
  }
  stick.addEventListener('pointerdown', e => {
    if (mode === 'siege' || mode === 'flight' || stickId !== undefined) return;
    capture(stick,e);
    const box = stick.getBoundingClientRect();
    radius = box.width * .25;
    originX = box.left + box.width / 2;
    originY = box.top + box.height / 2;
    // Calibrate on the knob. Keep outer-ring taps immediately directional.
    if (Math.hypot(e.clientX - originX, e.clientY - originY) <= radius) {
      originX = e.clientX;
      originY = e.clientY;
    }
    stickId = e.pointerId;
    move(e);
  });
  stick.addEventListener('pointermove', move);
  stick.addEventListener('lostpointercapture', e => {
    if (e.pointerId !== stickId) return;
    stickId = undefined;
    stickX = stickY = 0;
    knob.style.transform = '';
    setInput('stick', []);
  });

  function gamepads() {
    if (unavailable) return [];
    try {
      return Array.from(navigator.getGamepads());
    } catch {
      // An embedding page may forbid gamepad access.
      unavailable = true;
      display();
      return [];
    }
  }

  function frame(now) {
    requestAnimationFrame(frame);
    const dt = Math.min((now - previous) / 1000, .05);
    previous = now;
    const pads = gamepads();
    const device = pads.find(g => g?.connected);
    if ((device?.id || '') !== connected) {
      setInput('gamepad', []);
      connected = device?.id || '';
      waitForRelease = false;
      display();
    }
    const active = !document.hidden && !dialog.open && document.hasFocus();
    if (['garage','driving','resume'].includes(mode)) {
      // Send independent samples with their browser slots, including gaps.
      const axes = new Float32Array(pads.length * 2);
      // Only the on-screen stick supplies a target heading.
      const drive = active && mode === 'driving' && !pad.hidden;
      rallyDevices(mobile, keyboard, drive ? stickX : 0, drive ? stickY : 0, Uint32Array.from(pads, (g, index) => {
        if (!g?.connected) return 0xffffffff;
        if (!active) return 0;
        let mask = 0;
        for (let i=0; i<16; i++) if (g.buttons[i]?.pressed) mask |= 1 << i;
        axes[index * 2] = g.axes[0] || 0;
        axes[index * 2 + 1] = g.axes[1] || 0;
        return mask;
      }), axes);
      return;
    }
    if (!active) return;
    if (mode === 'prism' && !pad.hidden && paddleId === undefined) showPaddle(prismPosition());
    let x = 0, y = 0;
    if (device) {
      const pressed = n => !!device.buttons[n]?.pressed;
      x = Number(pressed(15)) - Number(pressed(14)) || device.axes[0] || 0;
      y = Number(pressed(13)) - Number(pressed(12)) || device.axes[1] || 0;
      if (waitForRelease) {
        if (!device.buttons.some(b => b.pressed) && Math.hypot(x,y) <= stickThreshold &&
            (mode !== 'siege' || Math.abs(device.axes[3] || 0) <= stickThreshold)) waitForRelease = false;
        else x = y = 0;
      }
      if (mode === 'demo') {
        const wake = !waitForRelease && (device.buttons.some(b => b.pressed) || Math.hypot(x,y) > stickThreshold);
        setInput('gamepad', wake ? ['Enter'] : []);
        return;
      }
      const keys = mode === 'siege' ? [] : directions(x,y);
      if (mode === 'siege' && !waitForRelease) {
        if (Math.abs(y) > stickThreshold) keys.push(y < 0 ? 'KeyW' : 'KeyS');
        const right = device.axes[3] || 0;
        if (Math.abs(right) > stickThreshold) keys.push(right < 0 ? 'KeyI' : 'KeyK');
      }
      mapping.forEach((code, n) => { if (!waitForRelease && code && pressed(n)) keys.push(code); });
      if (keys.length || sources.has('gamepad')) setInput('gamepad',keys);
    }
    if (mode === 'cards' && Math.hypot(x+stickX,y+stickY) > stickThreshold) {
      cursorX = clamp(cursorX + (x+stickX)*dt*.65, 0, 1);
      cursorY = clamp(cursorY + (y+stickY)*dt*.975, 0, 1);
      point();
    }
  }
  // Poll on desktop too. Devices can already be paired when the page opens.
  requestAnimationFrame(frame);
}

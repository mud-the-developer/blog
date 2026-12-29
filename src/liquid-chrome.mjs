// A liquid chrome field and the glass blocks in front of it, drawn in one WebGL scene so the
// metal really bends through each block's lip. Text stays in the page, above the canvas.

const MOTION_KEY = 'mud-blog-chrome-motion';
const OVERSCAN = 0.3; // Extra viewport heights drawn above and below, for scrolling between frames.
const SHADOW = 48;
const MAX_PIXELS = 5e6;
const FRAME = 1000 / 30;

const quad = `#version 300 es
in vec2 corner;
uniform vec4 area; // x, y, width, height in page pixels
uniform vec4 view; // the canvas in page pixels
out vec2 page;
void main() {
  page = area.xy + corner * area.zw;
  vec2 unit = (page - view.xy) / view.zw;
  gl_Position = vec4(unit.x * 2. - 1., 1. - unit.y * 2., 0., 1.);
}`;

const chrome = `#version 300 es
precision highp float;
in vec2 page;
uniform float time, dark, span;
uniform vec3 press; // pointer position and strength
out vec4 color;

// Each turn bends the plane by the one before it, which pinches straight bands into ribbons.
vec2 fold(vec2 p) {
  float t = time;
  vec2 away = p - press.xy;
  p += press.z * .6 * away * exp(-dot(away, away) * 5.);
  vec2 q = p * 1.7;
  for (float i = 1.; i < 5.; i++) {
    q += .78 / i * vec2(cos(i * 1.55 * q.y + .13 * t + i * 1.7), cos(i * 1.25 * q.x - .11 * t + i * .9));
  }
  return q;
}

void main() {
  vec2 p = page / span;
  vec2 q = fold(p);
  float x = q.x * .8 + q.y * .55;
  float w = fwidth(x);

  // The sheet shows in places and sinks back into a quiet pool between them.
  float open = smoothstep(-.25, .75, sin(.62 * q.x - .4 * q.y + 1.1) + .45 * sin(.9 * p.y + 1.6 * p.x));

  // Across a ribbon: a rounded face, a tight dark crease, a thin lit lip.
  float u = sin(2.6 * x);
  float soft = 2.6 * w;
  float body = smoothstep(-.15 - soft, .65 + soft, u);
  // Lines thinner than a pixel fade as they widen, so a tight pinch never shimmers.
  float crease = (1. - smoothstep(0., .16 + soft, abs(u - .02))) * .16 / (.16 + soft);
  float lip = (1. - smoothstep(0., .07 + soft, abs(u + .22))) * .07 / (.07 + soft);
  // Along it, the reflection rolls between bright and grey.
  float roll = smoothstep(0., 1., .5 + .5 * sin(2.1 * q.y - 1.3 * q.x + 1.6 * u) / (1. + soft));
  float face = body * mix(.42, 1., roll);
  float m = open * (face + .5 * lip) * (1. - .75 * crease);
  float murk = .5 + .5 * sin(1.1 * q.x + 1.4 * q.y);

  float black = .03 + .035 * murk + .62 * m;
  float white = .93 - .05 * murk - .46 * open * (body * mix(.85, .10, roll) + .55 * crease) + .06 * open * lip;
  float tone = mix(white, black, dark);
  vec3 warm = vec3(1.004, 1., .988), cool = vec3(.955, .985, 1.02);
  color = vec4(clamp(tone, 0., 1.) * mix(cool, warm, smoothstep(.25, .85, tone)), 1.);
}`;

const metal = `#version 300 es
precision highp float;
in vec2 page;
uniform sampler2D scene;
uniform vec4 view;
out vec4 color;
void main() {
  vec2 uv = (page - view.xy) / view.zw;
  color = vec4(textureLod(scene, vec2(uv.x, 1. - uv.y), 0.).rgb, 1.);
}`;

const glass = `#version 300 es
precision highp float;
in vec2 page;
uniform sampler2D scene;
uniform vec4 view, box;
uniform float radius, lip, dark, ratio;
uniform vec3 pointer;
out vec4 color;

vec3 behind(vec2 at, float lod) {
  vec2 uv = (at - view.xy) / view.zw;
  return textureLod(scene, vec2(uv.x, 1. - uv.y), lod).rgb;
}

float square(float x) { return x * x; }

float edge(vec2 p, vec2 b) {
  vec2 q = abs(p) - b + radius;
  return min(max(q.x, q.y), 0.) + length(max(q, 0.)) - radius;
}

void main() {
  vec2 b = box.zw * .5, p = page - box.xy - b;
  float d = edge(p, b);
  float pixel = 1. / ratio;
  float inside = clamp(.5 - d * ratio, 0., 1.);

  // Contact and ambient shadow, down and to the right of the light.
  float near = exp(-max(edge(p - vec2(2., 5.), b), 0.) / 7.);
  float far = exp(-max(edge(p - vec2(5., 16.), b), 0.) / 17.);
  float shadow = mix(.09 * near + .08 * far, .26 * near + .22 * far, dark);
  shadow *= 1. - smoothstep(${SHADOW - 14}., ${SHADOW}., d);
  if (inside <= 0.) { color = vec4(0., 0., 0., shadow); return; }

  vec2 q = abs(p) - b + radius;
  vec2 n = q.x > 0. && q.y > 0. ? normalize(q) : (q.x > q.y ? vec2(1., 0.) : vec2(0., 1.));
  // Ease the direction near the mitres so a bend never jogs along the diagonal.
  vec2 soft = max(q + lip * 1.2, 0.);
  n = normalize(mix(n, soft / max(length(soft), 1e-4), .85)) * sign(p);

  float s = clamp(-d / lip, 0., 1.), turn = 1. - s;
  float bend = turn * turn * (1. + turn);
  vec2 at = page - n * bend * lip * 1.8;

  // Clear lip, frosted face. The face blur gathers a ring of samples from a small level.
  float frost = smoothstep(.55, 1., s) * smoothstep(0., lip * 1.15, -d);
  vec3 face = vec3(0.);
  for (int i = 0; i < 8; i++) {
    float a = 2.39996 * float(i), k = sqrt((float(i) + .5) / 8.);
    face += behind(page + 30. * k * vec2(cos(a), sin(a)), 4.);
  }
  face /= 8.;
  vec3 veil = mix(vec3(.985, .992, 1.), vec3(.075, .080, .092), dark);
  float across = clamp(dot(p / b, vec2(.35, .65)) * .5 + .5, 0., 1.);
  // Thick enough for 4.5:1 secondary text over the darkest (light) or brightest (dark) metal.
  face = mix(face, veil, mix(mix(.78, .68, across), mix(.72, .78, across), dark));

  vec3 clear = behind(at, 0.);
  clear = mix(clear, mix(vec3(1.), vec3(.16, .18, .21), dark), mix(.12, .18, dark));
  // Ice gathers where the glass is thick.
  clear *= mix(vec3(1.), mix(vec3(.72, .82, .90), vec3(.62, .74, .86), dark), .75 * turn * turn);
  vec3 c = mix(clear, face, frost);

  // One light from the upper left: a lit glint, a quieter return, and the focused line inside.
  vec2 toLight = normalize(vec2(-.52, -.85));
  float lit = dot(n, toLight);
  float fine = 1. - smoothstep(0., 1.1 + pixel, abs(d + 1.4));
  float sheen = exp(-square((s - .22) / .16));
  c += fine * (.80 * pow(max(lit, 0.), 1.6) + .30 * pow(max(-lit, 0.), 4.)) * mix(1., .55, dark);
  c += sheen * (.20 * pow(max(lit, 0.), 3.) + .06 * pow(max(-lit, 0.), 3.)) * mix(1., .5, dark);
  float caustic = exp(-square((s - .80) / .10));
  c += caustic * mix(.16, .08, dark) * pow(max(-lit, 0.), 2.);
  c -= mix(.08, .05, dark) * exp(-square((s - .52) / .20)) * pow(max(-lit, 0.), 1.5);

  // The pointer carries a small lamp along the rim.
  vec2 lamp = page - pointer.xy;
  c += pointer.z * exp(-dot(lamp, lamp) / 26000.) * (fine * .4 + sheen * .12);

  // A thin cool contour keeps the block's boundary visible on bright metal.
  c = mix(c, mix(vec3(.37, .49, .57), vec3(.56, .66, .74), dark), .38 * (1. - smoothstep(0., .9 + pixel, abs(d + .5))) * (1. - max(lit, 0.)));

  float alpha = inside + shadow * (1. - inside);
  color = vec4(clamp(c, 0., 1.) * inside, alpha);
}`;

function link(gl, fragment) {
  const built = gl.createProgram();
  for (const [type, source] of [[gl.VERTEX_SHADER, quad], [gl.FRAGMENT_SHADER, fragment]]) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(built, shader);
  }
  gl.bindAttribLocation(built, 0, 'corner');
  gl.linkProgram(built);
  return built;
}

// Asking for any result before the driver finishes would block the page.
async function finish(gl, built, uniforms) {
  const parallel = gl.getExtension('KHR_parallel_shader_compile');
  while (parallel && !gl.isContextLost() && !gl.getProgramParameter(built, parallel.COMPLETION_STATUS_KHR)) {
    await new Promise((resolve) => { setTimeout(resolve, 16); });
  }
  if (!gl.getProgramParameter(built, gl.LINK_STATUS)) {
    const logs = [gl.getProgramInfoLog(built), ...(gl.getAttachedShaders(built) ?? []).map((shader) => gl.getShaderInfoLog(shader))];
    throw new Error(logs.filter(Boolean).join('\n') || 'The WebGL program did not link');
  }
  const at = Object.fromEntries(['area', 'view', ...uniforms].map((key) => [key, gl.getUniformLocation(built, key)]));
  return { built, at };
}

export async function createScene(canvas) {
  const gl = canvas.getContext('webgl2', {
    alpha: false, antialias: false, depth: false, powerPreference: 'low-power',
    failIfMajorPerformanceCaveat: true,
  });
  if (!gl) return null;
  const linked = [chrome, metal, glass].map((fragment) => link(gl, fragment));
  const passes = {
    chrome: await finish(gl, linked[0], ['time', 'dark', 'span', 'press']),
    metal: await finish(gl, linked[1], ['scene']),
    glass: await finish(gl, linked[2], ['scene', 'box', 'radius', 'lip', 'dark', 'ratio', 'pointer']),
  };
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

  const texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.MIRRORED_REPEAT);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.MIRRORED_REPEAT);
  const target = gl.createFramebuffer();
  let width = 0;
  let height = 0;

  function use({ built, at }, area, view) {
    gl.useProgram(built);
    gl.uniform4f(at.area, ...area);
    gl.uniform4f(at.view, ...view);
    return at;
  }

  return {
    gl,
    // `view` is the canvas and each block's `box` its border box, both in page pixels.
    draw({ view, ratio, time, dark, span, press, pointer, blocks }) {
      // One texel per page pixel is enough for the metal; only the glass edges need the full density.
      const w = Math.max(1, Math.round(view[2] * Math.min(ratio, 1)));
      const h = Math.max(1, Math.round(view[3] * Math.min(ratio, 1)));
      if (w !== width || h !== height) {
        [width, height] = [w, h];
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
        gl.bindFramebuffer(gl.FRAMEBUFFER, target);
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
      }
      gl.disable(gl.BLEND);
      gl.bindFramebuffer(gl.FRAMEBUFFER, target);
      gl.viewport(0, 0, w, h);
      let at = use(passes.chrome, view, view);
      gl.uniform1f(at.time, time);
      gl.uniform1f(at.dark, dark);
      gl.uniform1f(at.span, span);
      gl.uniform3f(at.press, press[0] / span, press[1] / span, press[2]);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      gl.generateMipmap(gl.TEXTURE_2D);

      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.viewport(0, 0, canvas.width, canvas.height);
      use(passes.metal, view, view);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);

      gl.enable(gl.BLEND);
      for (const { box, radius, lip } of blocks) {
        if (box[1] - SHADOW > view[1] + view[3] || box[1] + box[3] + SHADOW < view[1]) continue;
        const area = [box[0] - SHADOW, box[1] - SHADOW, box[2] + SHADOW * 2, box[3] + SHADOW * 2];
        at = use(passes.glass, area, view);
        gl.uniform4f(at.box, ...box);
        gl.uniform1f(at.radius, radius);
        gl.uniform1f(at.lip, lip);
        gl.uniform1f(at.dark, dark);
        gl.uniform1f(at.ratio, ratio);
        gl.uniform3f(at.pointer, ...pointer);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      }
    },
  };
}


async function mount(field) {
  const root = document.documentElement;
  const canvas = field.querySelector('canvas');
  const button = document.querySelector('[data-chrome-motion]');
  const media = (query) => window.matchMedia(`(${query})`);
  const plain = window.matchMedia('(prefers-reduced-transparency: reduce), (prefers-contrast: more), (forced-colors: active)');
  const calm = media('prefers-reduced-motion: reduce');
  const night = media('prefers-color-scheme: dark');
  if (plain.matches) await new Promise((resolve) => { plain.addEventListener('change', resolve, { once: true }); });

  let scene;
  try {
    scene = await createScene(canvas);
  } catch (error) {
    console.warn('The chrome background is unavailable.', error);
  }
  if (!scene || scene.gl.isContextLost()) return;

  let paused = false;
  try {
    paused = window.localStorage.getItem(MOTION_KEY) === 'paused';
  } catch {
    // Private windows can refuse storage; the choice then lasts for this page.
  }

  let lost = false;
  let request = 0;
  let urgent = true;
  let stale = true; // block positions need reading again
  let blocks = [];
  let view = [0, 0, 0, 0];
  let tallest = 0;
  let quality = 1;
  let slow = 0;
  let ratio = 1;
  let last = 0;
  let time = 8;
  let dark = null;
  let shine = 0;
  const cursor = { x: 0, y: 0, at: -1e4, dent: [0, 0], strength: 0 };

  const isDark = () => (root.dataset.theme ? root.dataset.theme === 'dark' : night.matches);
  const moving = () => !paused && !calm.matches;

  function measure() {
    stale = false;
    const top = window.scrollY;
    blocks = Array.from(document.querySelectorAll('[data-glass]'), (element) => {
      const { left, top: y, width, height } = element.getBoundingClientRect();
      const radius = Math.min(parseFloat(getComputedStyle(element).borderTopLeftRadius) || 0, width / 2, height / 2);
      return { box: [left + window.scrollX, y + top, width, height], radius, lip: Math.min(12, 7 + width / 160, height / 5) };
    }).filter(({ box }) => box[2] > 0 && box[3] > 0);
    const width = root.clientWidth;
    if (width !== view[2]) tallest = 0;
    // A phone's address bar changes the height while scrolling; keep the larger canvas.
    tallest = Math.max(tallest, window.innerHeight);
    const height = Math.min(Math.ceil(tallest * (1 + OVERSCAN * 2)), field.clientHeight);
    ratio = Math.min(window.devicePixelRatio || 1, 2, Math.sqrt(MAX_PIXELS / (width * height))) * quality;
    const [w, h] = [Math.round(width * ratio), Math.round(height * ratio)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    canvas.style.width = `${width}px`;
    canvas.style.height = `${height}px`;
    view = [0, view[1], width, height];
  }

  function draw(now) {
    // A frame can be stamped slightly before the event that asked for it.
    const step = Math.max(0, Math.min((now - last) / 1000, 0.1));
    last = now;
    if (stale) measure();
    if (!view[2] || !view[3]) return;
    // The folds turn at .13 and .11, so this is where both repeat; a growing number loses precision.
    if (moving()) time = (time + step) % (200 * Math.PI);
    const goal = isDark() ? 1 : 0;
    dark = dark === null || !moving() ? goal : dark + (goal - dark) * Math.min(1, step * 7);
    if (Math.abs(goal - dark) < 0.004) dark = goal;

    // The canvas moves with the page between frames, so glass stays on its block while scrolling.
    const lead = (view[3] - window.innerHeight) / 2;
    view[1] = Math.round(Math.max(0, Math.min(window.scrollY - lead, field.clientHeight - view[3])));
    canvas.style.transform = `translate3d(0, ${view[1]}px, 0)`;

    const awake = moving() && now - cursor.at < 900;
    if (!moving()) [cursor.strength, shine] = [0, 0];
    const [x, y] = [cursor.x + window.scrollX, cursor.y + window.scrollY];
    const follow = Math.min(1, step * 6);
    if (cursor.strength < 0.01) cursor.dent = [x, y];
    cursor.dent = [cursor.dent[0] + (x - cursor.dent[0]) * follow, cursor.dent[1] + (y - cursor.dent[1]) * follow];
    cursor.strength += ((awake ? 0.5 : 0) - cursor.strength) * Math.min(1, step * 2.4);
    shine += ((moving() && cursor.at > 0 ? 1 : 0) - shine) * follow;

    scene.draw({
      view, ratio, time, dark, blocks,
      span: Math.max(280, Math.min(560, 200 + view[2] * 0.25)),
      press: [...cursor.dent, cursor.strength],
      pointer: [x, y, shine],
    });
    if (!root.classList.contains('chrome-live')) {
      root.classList.add('chrome-live');
      label();
    }
  }

  // Two steps down when a device cannot keep up: fewer pixels, then a still picture.
  function pace(gap) {
    slow = gap > 48 && gap < 400 ? slow + 1 : Math.max(0, slow - 0.5);
    if (slow < 24) return;
    slow = 0;
    if (quality === 1) {
      quality = 0.6;
      stale = true;
    } else {
      paused = true;
      label();
    }
  }

  let previous = 0;
  function tick(now) {
    request = 0;
    if (lost || document.hidden) return;
    // Reading `matches` here can use up the change event, so this path must finish the job itself.
    if (plain.matches) {
      root.classList.remove('chrome-live');
      label();
      return;
    }
    if (previous && moving()) pace(now - previous);
    previous = moving() ? now : 0;
    if (urgent || now - last >= FRAME - 4) {
      urgent = false;
      draw(now);
    }
    if (moving()) request = requestAnimationFrame(tick);
  }

  function wake() {
    urgent = true;
    if (!request && !lost) {
      previous = 0;
      last = performance.now();
      request = requestAnimationFrame(tick);
    }
  }
  const relayout = () => {
    stale = true;
    wake();
  };

  function label() {
    if (!button) return;
    button.hidden = lost || calm.matches || plain.matches;
    button.textContent = paused ? 'Resume background' : 'Pause background';
  }

  function stop() {
    lost = true;
    cancelAnimationFrame(request);
    root.classList.remove('chrome-live');
    label();
  }

  window.addEventListener('scroll', wake, { passive: true });
  window.addEventListener('resize', relayout);
  window.addEventListener('pageshow', relayout);
  document.addEventListener('visibilitychange', wake);
  window.addEventListener('pointermove', ({ pointerType, clientX, clientY }) => {
    if (pointerType === 'touch') return;
    Object.assign(cursor, { x: clientX, y: clientY, at: performance.now() });
  }, { passive: true });
  night.addEventListener('change', wake);
  calm.addEventListener('change', () => {
    label();
    wake();
  });
  plain.addEventListener('change', () => {
    if (plain.matches) root.classList.remove('chrome-live');
    label();
    relayout();
  });
  new MutationObserver(wake).observe(root, { attributes: true, attributeFilter: ['data-theme'] });
  const resized = new ResizeObserver(relayout);
  resized.observe(field);
  for (const element of document.querySelectorAll('[data-glass]')) resized.observe(element);
  canvas.addEventListener('webglcontextlost', stop);
  button?.addEventListener('click', () => {
    paused = !paused;
    try {
      window.localStorage.setItem(MOTION_KEY, paused ? 'paused' : 'moving');
    } catch {
      // The choice still applies to this page.
    }
    label();
    wake();
  });
  label();
  wake();
}

if (typeof document !== 'undefined') {
  const field = document.querySelector('[data-chrome]');
  const start = () => (window.requestIdleCallback ?? window.setTimeout)(() => mount(field));
  if (field) {
    if (document.readyState === 'complete') start();
    else window.addEventListener('load', start, { once: true });
  }
}

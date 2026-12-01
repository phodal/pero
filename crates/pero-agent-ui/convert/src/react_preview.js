// Host for compiled React previews. Instances are reconciled by position, type
// and key. The native side owns input and passes time in milliseconds.
(() => {
  const marker = Symbol();
  const fragment = Symbol();
  const isScalar = value => typeof value === "string" || typeof value === "boolean" || Number.isFinite(value);
  const jsx = (type, props, key) => ({ [marker]: true, type, props: props ?? {}, key });
  const instances = new Map();
  const handlers = new Map();
  const timers = new Map();
  const frames = new Map();
  const globalEvents = new Map();
  const handles = new Map();
  const observers = new Set();
  let geometry = {};
  const scrollRequests = new Map();
  const attrsOverride = new Map();
  let focusRequest = null;
  const animations = new Map();
  let current, cursor, root, now = 0, timerId = 0, instanceId = 0;
  let changed = false;
  let visited = new Set();
  let effects = [];
  let warnings = new Set();
  const warn = error => {
    const location = error?.stack?.split("\n").find(line => line.includes(".js:"));
    warnings.add(location ? String(error) + " " + location.trim() : String(error));
  };

  function slot(init) {
    if (!current) throw new Error("Hook called outside a component");
    const index = cursor++;
    return current.hooks[index] ??= init();
  }
  const valueOf = value => typeof value === "function" ? value() : value;
  const same = (a, b) => a && b && a.length === b.length && a.every((v, i) => Object.is(v, b[i]));

  function effect(fn, deps) {
    const item = slot(() => ({}));
    if (!same(item.deps, deps)) {
      item.deps = deps;
      effects.push(() => {
        item.cleanup?.();
        const cleanup = fn();
        item.cleanup = typeof cleanup === "function" ? cleanup : undefined;
      });
    }
  }

  function memo(fn, deps) {
    const item = slot(() => ({ ready: false }));
    if (!item.ready || !same(item.deps, deps)) {
      item.ready = true;
      item.value = fn();
      item.deps = deps;
    }
    return item.value;
  }

  const react = {
    createElement(type, props, ...children) {
      return jsx(type, children.length ? {...props, children: children.length === 1 ? children[0] : children} : props, props?.key);
    },
    Fragment: fragment,
    Children: {
      toArray: children => [children].flat(Infinity).filter(value => value != null && typeof value !== "boolean"),
      map: (children, fn) => react.Children.toArray(children).map(fn),
      count: children => react.Children.toArray(children).length,
    },
    isValidElement: value => !!value?.[marker],
    cloneElement: (node, props, ...children) => react.createElement(node.type, {...node.props, ...props}, ...(children.length ? children : [node.props.children])),
    useState(init) {
      const item = slot(() => ({ value: valueOf(init) }));
      return [item.value, next => {
        const value = typeof next === "function" ? next(item.value) : next;
        if (!Object.is(value, item.value)) {
          item.value = value;
          changed = true;
        }
      }];
    },
    useRef: value => slot(() => ({ current: value })),
    useId: () => slot(() => ({ id: `pr-${current.id}-${cursor}` })).id,
    useMemo: memo,
    useCallback: (fn, deps) => memo(() => fn, deps),
    useEffect: effect,
    useLayoutEffect: effect,
    useImperativeHandle(ref, create, deps) {
      effect(() => {
        if (typeof ref === "function") ref(create());
        else if (ref) ref.current = create();
        return () => { if (ref && typeof ref !== "function") ref.current = null; };
      }, deps);
    },
    memo: type => type,
    forwardRef: type => props => type(props, props.ref),
  };

  function schedule(fn, delay, repeat) {
    const id = ++timerId;
    const ms = Math.max(repeat ? 1 : 0, Number(delay) || 0);
    timers.set(id, {fn, due: now + ms, repeat: repeat ? ms : 0, owner: current});
    return id;
  }
  function addEventListener(type, fn) {
    if (!globalEvents.has(type)) globalEvents.set(type, new Set());
    globalEvents.get(type).add(fn);
  }
  function removeEventListener(type, fn) {
    globalEvents.get(type)?.delete(fn);
  }

  Object.assign(globalThis, {
    setTimeout: (fn, ms) => schedule(fn, ms, false),
    setInterval: (fn, ms) => schedule(fn, ms, true),
    clearTimeout: id => timers.delete(id),
    clearInterval: id => timers.delete(id),
    requestAnimationFrame(fn) {
      const id = ++timerId;
      frames.set(id, {fn, owner: current});
      return id;
    },
    cancelAnimationFrame: id => frames.delete(id),
    performance: { now: () => now },
    addEventListener,
    removeEventListener,
    innerWidth: 1000,
    innerHeight: 750,
    matchMedia: query => ({
      matches: query.includes("prefers-color-scheme: dark") ? globalThis.__previewDark : query.includes("prefers-reduced-motion: reduce") ? globalThis.__previewReducedMotion : false, media: query,
      addEventListener() {}, removeEventListener() {},
      addListener() {}, removeListener() {},
    }),
    console: { log() {}, warn() {}, error() {} },
  });
  function dimensions(id) {
    const bounds = geometry[id] ?? {x: 0, y: 0, width: 0, height: 0};
    return {...bounds, left: bounds.x, top: bounds.y,
      right: bounds.x + bounds.width, bottom: bounds.y + bounds.height};
  }

  function query(root, selector) {
    const matches = item => selector.split(",").some(selector => {
      selector = selector.trim();
      if (selector.startsWith("#")) return item.attrs.id === selector.slice(1);
      if (selector.startsWith(".")) return String(item.attrs.className ?? "").split(/\s+/).includes(selector.slice(1));
      const attr = /^\[([^=\]]+)(?:=["']?([^"']*)["']?)?\]$/.exec(selector);
      if (attr) return attr[1] in item.attrs && (attr[2] === undefined || String(item.attrs[attr[1]]) === attr[2]);
      return item.type === selector;
    });
    return [...handlers].filter(([id, node]) => (!root || id.startsWith(root + "/")) && matches(node)).map(([id]) => handle(id));
  }

  function handle(id) {
    if (handles.has(id)) return handles.get(id);
    const element = {
      previewId: id,
      get tagName() { return handlers.get(id)?.type.toUpperCase() ?? ""; },
      get value() { return handlers.get(id)?.attrs.value ?? ""; },
      get checked() { return handlers.get(id)?.attrs.checked ?? false; },
      get scrollWidth() { return geometry[id]?.scroll_width ?? dimensions(id).width; },
      get scrollHeight() { return geometry[id]?.scroll_height ?? dimensions(id).height; },
      get scrollLeft() { return geometry[id]?.scroll_left ?? 0; },
      set scrollLeft(left) { element.scrollTo({left}); },
      get scrollTop() { return geometry[id]?.scroll_top ?? 0; },
      set scrollTop(top) { element.scrollTo({top}); },
      scrollTo(options, y) {
        if (typeof options !== "object") options = {left: options, top: y};
        scrollRequests.set(id, {id, ...scrollRequests.get(id), left: options.left, top: options.top});
      },
      addEventListener(name, fn) {
        if (!element.listeners.has(name)) element.listeners.set(name, new Set());
        element.listeners.get(name).add(fn);
      },
      removeEventListener(name, fn) { element.listeners.get(name)?.delete(fn); },
      listeners: new Map(),
      getContext: () => null,
      getTotalLength: () => globalThis.__svgPathLength(String(handlers.get(id)?.attrs.d ?? "")),
      get offsetWidth() { return dimensions(id).width; },
      get offsetHeight() { return dimensions(id).height; },
      get clientWidth() { return dimensions(id).width; },
      get clientHeight() { return dimensions(id).height; },
      style: {
        setProperty(name, value) { this[name] = value; },
        removeProperty(name) { const value = this[name]; delete this[name]; return value; },
        getPropertyValue(name) { return this[name] ?? ""; },
      },
      getBoundingClientRect: () => dimensions(id),
      getAnimations: () => [...(animations.get(id) ?? [])],
      getAttribute(key) { return handlers.get(id)?.attrs[key] ?? null; },
      hasAttribute(key) { return this.getAttribute(key) !== null; },
      setAttribute(key, value) {
        if (!attrsOverride.has(id)) attrsOverride.set(id, {});
        attrsOverride.get(id)[key] = String(value);
        if (handlers.has(id)) handlers.get(id).attrs[key] = String(value);
      },
      removeAttribute(key) {
        if (!attrsOverride.has(id)) attrsOverride.set(id, {});
        attrsOverride.get(id)[key] = null;
        if (handlers.has(id)) delete handlers.get(id).attrs[key];
      },
      toggleAttribute(key, force) {
        const enabled = force ?? !element.hasAttribute(key);
        if (enabled) element.setAttribute(key, "");
        else element.removeAttribute(key);
        return enabled;
      },
      get dataset() {
        return Object.fromEntries(Object.entries(handlers.get(id)?.attrs ?? {}).filter(([key]) => key.startsWith("data-")).map(([key, value]) => [key.slice(5).replace(/-([a-z])/g, (_, c) => c.toUpperCase()), value]));
      },
      querySelector: selector => query(id, selector)[0] ?? null,
      querySelectorAll: selector => query(id, selector),
      contains: other => other?.previewId === id || other?.previewId?.startsWith(id + "/"),
      closest(selector) {
        const matches = query(null, selector);
        for (let current = id; current; current = handlers.get(current)?.parent) {
          const found = matches.find(node => node.previewId === current);
          if (found) return found;
        }
        return null;
      },
      click() {
        if (!handlers.get(id)?.attrs.disabled) globalThis.__pero.dispatch(id, "onClick", {button: 0});
      },
      focus() {
        globalThis.document.activeElement = element;
        focusRequest = id;
      },
      animate(frames, options) {
        if (typeof options === "number") options = {duration: options};
        const start = now;
        const active = animations.get(id) ?? new Set();
        animations.set(id, active);
        let finish, reject;
        const finished = new Promise((resolve, error) => { finish = resolve; reject = error; });
        finished.catch(() => {});
        const source = Array.isArray(frames) ? frames : invertFrames(frames);
        const steps = source.map((frame, i) => {
          const {offset, easing, composite, ...props} = frame ?? {};
          return {
            offset: Number.isFinite(offset) ? offset : (source.length === 1 ? 1 : i / (source.length - 1)),
            style: Object.fromEntries(Object.entries(props).filter(([, value]) => isScalar(value))),
          };
        });
        const state = {
          frames: steps, options, start, finished,
          get currentTime() { return now - start; },
          cancel() { active.delete(state); clearTimeout(timer); reject(new Error("Animation cancelled")); },
        };
        active.add(state);
        const span = (options?.duration ?? 0) * (options?.iterations ?? 1) + (options?.delay ?? 0);
        const timer = Number.isFinite(span) ? setTimeout(() => {
          if (!["both", "forwards"].includes(options?.fill)) active.delete(state);
          finish();
        }, span) : 0;
        return state;
      },
    };
    handles.set(id, element);
    return element;
  }

  function invertFrames(frames) {
    const steps = [];
    for (const [key, value] of Object.entries(frames ?? {})) {
      const values = Array.isArray(value) ? value : [value];
      values.forEach((value, index) => { (steps[index] ??= {})[key] = value; });
    }
    return steps;
  }

  class Observer {
    constructor(callback) { this.callback = callback; this.nodes = new Map(); observers.add(this); }
    observe(target) { if (target?.previewId) this.nodes.set(target.previewId, undefined); }
    unobserve(target) { this.nodes.delete(target?.previewId); }
    disconnect() { this.nodes.clear(); observers.delete(this); }
  }
  globalThis.IntersectionObserver = class extends Observer { intersection = true; };
  globalThis.ResizeObserver = Observer;
  globalThis.MutationObserver = class extends Observer { mutation = true; };

  function updateObservers() {
    for (const observer of observers) {
      const entries = [];
      for (const [id, previous] of observer.nodes) {
        const box = dimensions(id);
        if (!geometry[id] && !observer.intersection && !observer.mutation) continue;
        const visible = !geometry[id] || (box.right > 0 && box.bottom > 0 && box.left < innerWidth && box.top < innerHeight);
        const next = observer.mutation ? handlers.get(id)?.contents
          : observer.intersection ? visible : `${box.width}/${box.height}`;
        if (previous !== next) {
          observer.nodes.set(id, next);
          if (!observer.mutation || previous !== undefined) entries.push({target: handle(id), contentRect: box, boundingClientRect: box, isIntersecting: visible});
        }
      }
      if (entries.length) {
        try { observer.callback(entries, observer); }
        catch (error) { warn(error); }
      }
    }
  }

  globalThis.getComputedStyle = node => {
    const computed = node?.previewId ? JSON.parse(__readComputedStyle(node.previewId)) : null;
    return {
      ...node?.style,
      ...computed,
      getPropertyValue: name => computed?.[name] ?? node?.style?.[name] ?? "",
    };
  };
  globalThis.CSS = {
    escape: value => String(value).replace(/[^\w-]/g, c => "\\" + c),
    supports: (property, value) => value !== undefined && globalThis.__supportsCss(property, value),
  };
  globalThis.window = globalThis;
  globalThis.document = {
    addEventListener, removeEventListener, activeElement: null, hidden: false,
    documentElement: { clientWidth: 1000, clientHeight: 750, dir: "ltr" },
    body: {}, querySelector: selector => query(null, selector)[0] ?? null,
    createElement: tag => tag === "canvas" ? {getContext: () => null} : {},
    fonts: {ready: Promise.resolve()},
  };
  globalThis.navigator = { platform: "MacIntel", userAgent: "Pero Preview" };
  Date.now = () => 1700000000000 + Math.round(now);

  const pathPart = key => encodeURIComponent(String(key));
  function emit(node, id, parent) {
    if (node == null || typeof node === "boolean") return [];
    if (typeof node === "string" || typeof node === "number") return [{text: {id, text: String(node)}}];
    if (Array.isArray(node)) {
      return node.flatMap((child, index) => emit(child, `${id}/${pathPart(child?.key ?? index)}`, parent));
    }
    if (!node[marker]) return [];
    const {type, props} = node;
    if (type === fragment) return emit(props.children, id, parent);
    if (typeof type === "function") {
      let instance = instances.get(id);
      if (!instance || instance.type !== type) {
        dispose(instance);
        instance = {type, hooks: [], id: ++instanceId};
        instances.set(id, instance);
      }
      visited.add(id);
      const previous = current;
      const previousCursor = cursor;
      current = instance;
      cursor = 0;
      try {
        return emit(type(props), `${id}/render`, parent);
      } finally {
        current = previous;
        cursor = previousCursor;
      }
    }
    if (typeof type !== "string") {
      warnings.add("Unsupported React element type");
      return [];
    }
    if (["style", "script", "meta", "link", "title"].includes(type)) return [];
    const attrs = {};
    const bindings = {};
    for (const [key, value] of Object.entries(props)) {
      if (/^on[A-Z]/.test(key) && typeof value === "function") bindings[key] = value;
      else if (key !== "children" && key !== "ref" && key !== "style"
          && isScalar(value)) attrs[key] = value;
    }
    for (const [key, value] of Object.entries(attrsOverride.get(id) ?? {})) {
      if (value === null) delete attrs[key];
      else attrs[key] = value;
    }
    const events = Object.keys(bindings);
    handlers.set(id, { id, parent, bindings, attrs, type });
    const element = props.ref ? handle(id) : handles.get(id);
    if (element) {
      if (typeof props.ref === "function") props.ref(element);
      else if (props.ref) props.ref.current = element;
    }
    const style = Object.fromEntries(Object.entries({...props.style, ...element?.style}).filter(([, value]) => isScalar(value)));
    const motion = [...(animations.get(id) ?? [])].map(({frames, options, start}) => ({
      frames, duration: Number.isFinite(Number(options?.duration)) ? Number(options.duration) : undefined,
      delay: Number.isFinite(Number(options?.delay)) ? Number(options.delay) : undefined, started: start,
      iterations: Number.isFinite(options?.iterations) ? options.iterations : options?.iterations === Infinity ? "infinite" : 1,
      easing: typeof options?.easing === "string" ? options.easing : undefined,
      fill: typeof options?.fill === "string" ? options.fill : undefined,
      direction: typeof options?.direction === "string" ? options.direction : undefined,
    }));
    const children = emit(props.children, `${id}/children`, id);
    if ([...observers].some(observer => observer.mutation && observer.nodes.has(id))) {
      handlers.get(id).contents = JSON.stringify(children);
    }
    return [{element: {id, tag: type, attrs, style, events, motion, children}}];
  }

  function dispose(instance) {
    if (!instance) return;
    for (const item of instance.hooks) item.cleanup?.();
    for (const [id, timer] of timers) if (timer.owner === instance) timers.delete(id);
    for (const [id, frame] of frames) if (frame.owner === instance) frames.delete(id);
  }

  function advance(time) {
    now = time;
    const readyFrames = [...frames];
    // Callbacks scheduled by a callback are eligible on the next frame.
    const due = [...timers].filter(([, timer]) => timer.due <= now)
      .sort(([, a], [, b]) => a.due - b.due);
    for (const [id, timer] of due) {
      if (!timers.has(id)) continue;
      if (timer.repeat) timer.due += timer.repeat * (Math.floor((now - timer.due) / timer.repeat) + 1);
      else timers.delete(id);
      const previous = current;
      current = timer.owner;
      try { timer.fn(); }
      catch (error) { warn(error); }
      finally { current = previous; }
    }
    for (const [id, frame] of readyFrames) {
      if (!frames.delete(id)) continue;
      const previous = current;
      current = frame.owner;
      try { frame.fn(time); }
      catch (error) { warn(error); }
      finally { current = previous; }
    }
  }

  globalThis.__pero = {
    react, jsxRuntime: { jsx, jsxs: jsx, jsxDEV: jsx, Fragment: fragment },
    start(value) {
      root = typeof value === "function" ? jsx(value, {}) : value;
    },
    snapshot(time, width, height, bounds, dark, reducedMotion) {
      const previousGeometry = geometry;
      geometry = bounds;
      for (const id of Object.keys(bounds)) {
        const before = previousGeometry[id];
        const after = bounds[id];
        if (before && (before.scroll_left !== after.scroll_left || before.scroll_top !== after.scroll_top)) {
          this.dispatch(id, "onScroll", {});
        }
      }
      document.documentElement.clientWidth = width;
      document.documentElement.clientHeight = height;
      globalThis.__previewDark = dark;
      globalThis.__previewReducedMotion = reducedMotion;
      globalThis.innerWidth = width;
      globalThis.innerHeight = height;
      advance(time);
      let tree;
      for (let pass = 0; pass < 12; pass++) {
        changed = false;
        effects = [];
        visited = new Set();
        handlers.clear();
        tree = emit(root, "root", null);
        for (const [id, instance] of instances) if (!visited.has(id)) {
          dispose(instance);
          instances.delete(id);
        }
        updateObservers();
        for (const run of effects) {
          try { run(); }
          catch (error) { warn(error); }
        }
        if (!changed) break;
        if (pass === 11) warnings.add("State updates did not settle");
      }
      for (const id of handles.keys()) if (!handlers.has(id)) {
        handles.delete(id);
        animations.delete(id);
        attrsOverride.delete(id);
      }
      const focus = focusRequest;
      focusRequest = null;
      const scroll = [...scrollRequests.values()];
      scrollRequests.clear();
      return JSON.stringify({tree, focus, scroll, warnings: [...warnings]});
    },
    dispatch(id, name, input) {
      // Native hover tracking crosses each element boundary once. Enter/leave
      // are delivered at that boundary, while other events follow the bubble path.
      const boundaryEvent = /^on(?:Mouse|Pointer)(?:Enter|Leave)$/.test(name);
      const path = [];
      for (let item = id; item; item = handlers.get(item)?.parent) {
        const node = handlers.get(item);
        if (node) path.push(node);
        if (boundaryEvent) break;
      }
      if (!path.length) return false;
      let stopped = false;
      let prevented = false;
      const target = Object.create(handle(id));
      Object.defineProperties(target, Object.fromEntries(Object.entries({
        value: input.value ?? path[0].attrs.value ?? "",
        checked: input.checked ?? path[0].attrs.checked ?? false,
        tagName: path[0].type.toUpperCase(),
        dataset: Object.fromEntries(Object.entries(path[0].attrs).filter(([key]) => key.startsWith("data-")).map(([key, value]) => [key.slice(5).replace(/-([a-z])/g, (_, c) => c.toUpperCase()), value])),
      }).map(([key, value]) => [key, {value}])));
      const event = {
        ...input, target, currentTarget: target, nativeEvent: input,
        stopPropagation() { stopped = true; },
        preventDefault() { prevented = true; },
      };
      for (const item of path.slice().reverse()) {
        if (stopped) break;
        event.currentTarget = handle(item.id);
        item.bindings[name + "Capture"]?.(event);
      }
      for (const item of path) {
        if (stopped) break;
        event.currentTarget = handle(item.id);
        item.bindings[name]?.(event);
        const type = name.slice(2).toLowerCase();
        for (const listener of handles.get(item.id)?.listeners.get(type) ?? []) listener(event);
      }
      if (!stopped && !boundaryEvent) {
        const type = name.slice(2).toLowerCase();
        for (const fn of globalEvents.get(type) ?? []) fn(event);
      }
      return prevented;
    },
  };
})();

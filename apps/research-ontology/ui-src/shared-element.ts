/**
 * Draws the shared-element ghost between a graph tag and the object page title. It measures the far end on every
 * frame, so the ghost lands where that end is now; shared-motion.ts decides the pose. Reduced motion draws nothing,
 * and turning it on mid-flight ends the flight at its next frame, showing the far end.
 */
import { flightDone, flightFrame, launch, stepFlight, type Flight, type Shape, type Target } from './shared-motion';

/** One trip: `id` names the object, so a turnaround on the same object starts from wherever the ghost had got to. */
export type Leg = {
  id: string; label: string; direction: 'open' | 'back'; from: Shape | null;
  to: () => Target; destination?: () => HTMLElement | null;
};

export function mountSharedElement(layer: HTMLElement) {
  const ghost = document.createElement('div'), chrome = document.createElement('span'), label = document.createElement('span');
  ghost.className = 'ontology-shared';
  chrome.className = 'ontology-shared-chrome';
  label.className = 'ontology-shared-label';
  ghost.setAttribute('aria-hidden', 'true');
  ghost.append(chrome, label);
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  let flight: Flight | null = null, leg: Leg | null = null, hidden: HTMLElement | null = null, frameId = 0, last = 0;

  /* The far end is transparent while the ghost flies onto it (still focusable), and always comes back, however the flight ends. */
  const conceal = (element: HTMLElement | null) => {
    if (element === hidden) return;
    if (hidden) hidden.style.opacity = '';
    hidden = element;
    if (hidden) hidden.style.opacity = '0';
  };
  const settle = () => {
    cancelAnimationFrame(frameId);
    frameId = last = 0;
    flight = leg = null;
    conceal(null);
    ghost.remove();
  };
  const draw = (current: Flight) => {
    const {shape, opacity} = flightFrame(current), area = layer.getBoundingClientRect();
    ghost.dataset.landing = current.landing;
    ghost.style.transform = `translate(${shape.x - area.left}px, ${shape.y - area.top}px)`;
    ghost.style.width = shape.width + 'px';
    ghost.style.height = shape.height + 'px';
    ghost.style.fontSize = shape.font + 'px';
    ghost.style.opacity = String(opacity);
    ghost.style.setProperty('--shared-chrome', String(shape.chrome));
  };
  const step = (now: number) => {
    frameId = 0;
    if (!flight || !leg) return;
    if (reducedMotion.matches) return settle();
    const dt = last ? (now - last) / 1000 : 0;
    last = now;
    flight = stepFlight(flight, leg.to(), dt);
    conceal(flight.landing === 'fly' ? leg.destination?.() ?? null : null);
    if (flightDone(flight)) return settle();
    draw(flight);
    frameId = requestAnimationFrame(step);
  };

  function fly(next: Leg) {
    const pose = flight && leg?.id === next.id ? flightFrame(flight) : null;
    const from = pose && pose.opacity > 0.5 ? pose.shape : next.from;
    settle();
    if (!from || reducedMotion.matches) return;
    leg = next;
    flight = launch(from);
    label.textContent = next.label;
    ghost.dataset.direction = next.direction;
    draw(flight);
    layer.append(ghost);
    frameId = requestAnimationFrame(step);
  }
  return {fly, cancel: settle};
}

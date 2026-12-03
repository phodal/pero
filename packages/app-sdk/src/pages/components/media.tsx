import { useLayoutEffect, useRef, useState, type CSSProperties, type JSX, type ReactNode } from "react";
import { usePageAsset, type CanvasPageAsset } from "../host.js";

interface MediaDimensions {
  width?: number | string;
  height?: number;
  ratio?: number | string;
}

function positive(value: number | undefined): value is number {
  return value !== undefined && Number.isFinite(value) && value > 0;
}

function measuredRatio(asset: CanvasPageAsset | undefined): number | undefined {
  return asset && positive(asset.width) && positive(asset.height) ? asset.width / asset.height : undefined;
}

function aspectRatio(ratio: MediaDimensions["ratio"]): number | undefined {
  const parts = typeof ratio === "string" ? ratio.split("/").map(Number) : [ratio];
  const [width, height = 1] = parts;
  return parts.length <= 2 && positive(width) && positive(height) ? width / height : undefined;
}

function MediaFrame({ caption, width, height, ratio, children }: MediaDimensions & {
  caption?: string; children: ReactNode;
}) {
  const sized = height !== undefined || ratio !== undefined;
  return <figure className="pero-page-media" style={{ width }}>
    <div className="pero-page-media-box" data-sized={sized || undefined} style={{ height, aspectRatio: ratio }}>
      {children}
    </div>
    {caption && <figcaption>{caption}</figcaption>}
  </figure>;
}

type MediaState = "waiting" | "unavailable" | "ready" | "failed";
type LoadState = Exclude<MediaState, "unavailable">;

function MediaFallback({ alt, state, preview }: {
  alt: string; state: MediaState; preview?: string;
}) {
  return <div className="pero-page-media-placeholder" data-media-state={state} role={alt ? "img" : undefined} aria-label={alt || undefined}>
    {preview && state === "waiting" && <img className="pero-page-media-preview" src={preview} alt="" aria-hidden="true" />}
    <span>{alt}</span>
  </div>;
}

function fallbackState(state: LoadState, asset: CanvasPageAsset | undefined): MediaState {
  return state === "waiting" && !asset ? "unavailable" : state;
}

type CompactPicture = { fit: "contain" | "cover"; backdrop?: string };

function compactPicture(image: HTMLImageElement): CompactPicture | undefined {
  if (!image.naturalWidth || !image.naturalHeight) return;
  const size = 16;
  const canvas = image.ownerDocument.createElement("canvas");
  canvas.width = canvas.height = size;
  const context = canvas.getContext("2d");
  if (!context) return;
  context.drawImage(image, 0, 0, size, size);

  let pixels: Uint8ClampedArray;
  try {
    pixels = context.getImageData(0, 0, size, size).data;
  } catch (error) {
    // A host can provide a displayable cross-origin asset that cannot be sampled.
    if (!(error instanceof DOMException && error.name === "SecurityError")) throw error;
    return;
  }

  const [red, green, blue, alpha] = pixels;
  const transparent = alpha < 24;
  let other = 0;
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      if (x !== 0 && y !== 0 && x !== size - 1 && y !== size - 1) continue;
      const index = (y * size + x) * 4;
      const difference = transparent ? pixels[index + 3] : Math.max(
        Math.abs(pixels[index] - red), Math.abs(pixels[index + 1] - green),
        Math.abs(pixels[index + 2] - blue), Math.abs(pixels[index + 3] - alpha),
      );
      if (difference >= 24) other++;
    }
  }
  if (other > 6) return { fit: "cover" };
  return { fit: "contain", backdrop: transparent ? "transparent" : `rgb(${red} ${green} ${blue} / ${alpha / 255})` };
}

function Picture({ asset, alt, fit = "contain", failed, adaptToPhone }: {
  asset: CanvasPageAsset | undefined; alt: string; fit?: ImageProps["fit"]; failed?: boolean; adaptToPhone?: boolean;
}) {
  const [state, setState] = useState<LoadState>("waiting");
  const [compact, setCompact] = useState<CompactPicture>();
  const image = useRef<HTMLImageElement>(null);
  useLayoutEffect(() => {
    if (adaptToPhone && state === "ready" && image.current) setCompact(compactPicture(image.current));
  }, [adaptToPhone, state]);
  return <>
    {asset?.src && state !== "failed" && <img
      ref={image} src={asset.src} alt={alt} loading="lazy" className="pero-page-media-image"
      data-ready={state === "ready" || undefined} aria-hidden={state !== "ready" || undefined}
      data-fit={fit} data-compact-fit={adaptToPhone ? compact?.fit : undefined}
      style={adaptToPhone && compact?.backdrop ? { "--pero-page-picture-backdrop": compact.backdrop } as CSSProperties : undefined}
      onLoad={() => setState("ready")} onError={() => setState("failed")} />}
    {state !== "ready" && <MediaFallback alt={alt} state={failed ? "failed" : fallbackState(state, asset)} preview={asset?.preview} />}
  </>;
}

export interface ImageProps extends MediaDimensions {
  src: string;
  alt: string;
  caption?: string;
  fit?: "contain" | "cover";
}

export function Image({ src, alt, caption, fit, width, height, ratio }: ImageProps): JSX.Element {
  const hosted = usePageAsset(src);
  const asset = /^data:image\/[a-z0-9.+-]+[;,]/i.test(src) ? { src } : hosted;
  return <MediaFrame caption={caption} width={width} height={positive(height) ? height : undefined}
    ratio={measuredRatio(hosted) ?? aspectRatio(ratio)}>
    <Picture key={asset?.src ?? src} alt={alt} asset={asset} fit={fit} adaptToPhone={positive(height) && fit !== "contain"} />
  </MediaFrame>;
}

export interface VideoProps extends ImageProps {
  poster?: string;
  autoplay?: boolean;
  loop?: boolean;
  controls?: boolean;
}

function VideoPlayer({ asset, poster, alt, autoplay, loop, controls, fit }: {
  asset?: CanvasPageAsset; poster?: CanvasPageAsset; alt: string;
  autoplay: boolean; loop: boolean; controls: boolean; fit: VideoProps["fit"];
}) {
  const [state, setState] = useState<LoadState>("waiting");
  return <>
    {asset?.src && state !== "failed" && <video src={asset.src} poster={poster?.src}
      className="pero-page-media-video" data-ready={state === "ready" || undefined}
      aria-label={alt} aria-hidden={state !== "ready" || undefined} style={{ objectFit: fit }}
      autoPlay={autoplay} muted={autoplay} controls={controls} playsInline loop={loop} preload="metadata"
      onLoadedMetadata={() => setState("ready")} onError={() => setState("failed")} />}
    {state !== "ready" && (poster ? <Picture key={poster.src} asset={poster} alt={alt} fit={fit} failed={state === "failed"} /> :
      <MediaFallback alt={alt} state={fallbackState(state, asset)} />)}
  </>;
}

export function Video({ src, alt, poster, caption, autoplay = true, loop = autoplay,
  controls = true, fit = "contain", ratio, width, height }: VideoProps): JSX.Element {
  const asset = usePageAsset(src);
  const posterAsset = usePageAsset(poster);
  const dimensions = measuredRatio(posterAsset) ?? aspectRatio(ratio) ?? measuredRatio(asset) ?? 16 / 9;
  return <MediaFrame caption={caption} width={width} height={positive(height) ? height : undefined} ratio={dimensions}>
    <VideoPlayer key={asset?.src ?? src} asset={asset} poster={posterAsset} alt={alt}
      autoplay={autoplay} loop={loop} controls={controls} fit={fit} />
  </MediaFrame>;
}

export interface AudioProps { src: string; alt: string; caption?: string; loop?: boolean; width?: number | string }

function AudioPlayer({ asset, alt, loop }: { asset?: CanvasPageAsset; alt: string; loop?: boolean }) {
  const [failed, setFailed] = useState(false);
  return asset?.src && !failed ?
    <audio src={asset.src} aria-label={alt} controls loop={loop} preload="metadata" onError={() => setFailed(true)} /> :
    <MediaFallback alt={alt} state={fallbackState(failed ? "failed" : "waiting", asset)} />;
}

export function Audio({ src, alt, caption, loop, width }: AudioProps): JSX.Element {
  const asset = usePageAsset(src);
  return <MediaFrame caption={caption} width={width}>
    <AudioPlayer key={asset?.src ?? src} asset={asset} alt={alt} loop={loop} />
  </MediaFrame>;
}

export interface GalleryPhoto { src: string; alt?: string }
export interface GalleryProps { photos: readonly GalleryPhoto[]; height?: number }
const maxGalleryPhotos = 8;

export function Gallery({ photos, height = 360 }: GalleryProps): JSX.Element | null {
  const track = useRef<HTMLDivElement>(null);
  const [index, setIndex] = useState(0);
  const visible = photos.slice(0, maxGalleryPhotos);
  if (!visible.length) return null;
  const last = visible.length - 1;
  const current = Math.min(index, last);

  function showPhoto(position: number) {
    const element = track.current;
    if (!element) return;
    const direction = getComputedStyle(element).direction === "rtl" ? -1 : 1;
    const next = Math.max(0, Math.min(last, position));
    element.scrollTo({ left: direction * next * element.clientWidth });
    setIndex(next);
  }

  return <div className="pero-page-gallery">
    <div ref={track} className="pero-page-gallery-track" tabIndex={last > 0 ? 0 : undefined}
      role="group" aria-label="Gallery"
      onScroll={event => {
        const element = event.currentTarget;
        if (element.clientWidth) setIndex(Math.min(last, Math.round(Math.abs(element.scrollLeft) / element.clientWidth)));
      }}
      onKeyDown={event => {
        const direction = getComputedStyle(event.currentTarget).direction === "rtl" ? -1 : 1;
        if (last === 0) return;
        switch (event.key) {
          case "ArrowRight": showPhoto(current + direction); break;
          case "ArrowLeft": showPhoto(current - direction); break;
          case "Home": showPhoto(0); break;
          case "End": showPhoto(last); break;
          default: return;
        }
        event.preventDefault();
      }}>
      {visible.map((photo, position) => <div key={position} aria-hidden={position !== current || undefined}>
        <Image src={photo.src} alt={photo.alt ?? ""} height={height} width="100%" fit="cover" />
      </div>)}
    </div>
    {last > 0 && <div className="pero-page-gallery-nav" role="group" aria-label="Photos">
      {visible.map((_, position) => <button type="button" key={position} aria-pressed={current === position}
        aria-label={`Show photo ${position + 1}`} onClick={() => showPhoto(position)}>{position + 1}</button>)}
    </div>}
  </div>;
}

import { useState, type JSX, type ReactNode } from "react";
import { formatValue } from "../chart-model.js";
import { usePageAsset } from "../host.js";
import { pageBlocks } from "./blocks.js";
import { Properties, type PropertyItem } from "./lists.js";
import { Gallery, Image, type GalleryPhoto } from "./media.js";
import { OverflowX } from "./overflow-x.js";

export interface CardCarouselProps { children: ReactNode; label?: string }
export function CardCarousel({ children, label }: CardCarouselProps): JSX.Element | null {
  const cards = pageBlocks(children);
  if (!cards.length) return null;
  return <div className="pero-page-card-carousel" role="region" aria-label={label ?? "Cards"}>
    <div className="pero-page-card-carousel-items">{cards.map(({ node, key }) => <div key={key}>{node}</div>)}</div>
  </div>;
}

export interface CardGridProps { children: ReactNode; label?: string }
export function CardGrid({ children, label }: CardGridProps): JSX.Element | null {
  const cards = pageBlocks(children);
  if (!cards.length) return null;
  return <div className="pero-page-card-grid" role="group" aria-label={label}>
    <div className="pero-page-card-grid-items">{cards.map(({ node, key }) => <div key={key}>{node}</div>)}</div>
  </div>;
}

function validRating(rating: number): boolean {
  return Number.isFinite(rating) && rating >= 0 && rating <= 5;
}

function reviewCount(reviews: number | string): string {
  return typeof reviews === "number" ? formatValue(reviews) : reviews;
}

function RatingStars({ rating }: { rating: number }) {
  return <span className="pero-page-rating-stars" aria-hidden="true">
    ★★★★★<span style={{ inlineSize: `${rating * 20}%` }}>★★★★★</span>
  </span>;
}

export interface RatingSummaryProps { rating: number; reviews?: number | string }
export function RatingSummary({ rating, reviews }: RatingSummaryProps): JSX.Element | null {
  if (!validRating(rating)) return null;
  const heading = `${formatValue(rating)} out of 5`;
  return <div className="pero-page-rating-summary" role="img"
    aria-label={reviews === undefined ? heading : `${heading}, ${reviewCount(reviews)} ratings`}>
    <strong>{formatValue(rating)}</strong>
    <RatingStars rating={rating} />
    {reviews !== undefined && <small>{reviewCount(reviews)} ratings</small>}
  </div>;
}

export interface ProductItem {
  title: string;
  price?: string;
  note?: string;
  store?: string;
  storeMark?: string;
  rating?: number;
  reviews?: number | string;
  image?: string;
  alt?: string;
  badge?: string;
  href?: string;
}

export interface ProductCardProps extends ProductItem {
  imageHeight?: number;
  photos?: readonly GalleryPhoto[];
  details?: readonly PropertyItem[];
  viewLabel?: string;
  compact?: boolean;
  children?: ReactNode;
}

function StoreMark({ store, mark }: { store: string; mark?: string }) {
  const asset = usePageAsset(mark);
  const [failed, setFailed] = useState<string>();
  return asset?.src && failed !== asset.src ?
    <img className="pero-page-product-store-mark" src={asset.src} alt="" onError={() => setFailed(asset.src)} /> :
    <span className="pero-page-product-store-mark" aria-hidden="true">{Array.from(store.trim())[0]?.toLocaleUpperCase()}</span>;
}

function ProductSummary({ item, heading, showReviews = true }: { item: ProductItem; heading?: ReactNode; showReviews?: boolean }) {
  const { title, badge, price, note, store, storeMark, rating, reviews } = item;
  const rated = rating !== undefined && validRating(rating);
  return <div className="pero-page-product-summary">
    <div className="pero-page-product-heading">
      {heading ?? <strong>{title}</strong>}
      {badge && <small className="pero-page-product-badge">{badge}</small>}
    </div>
    {(price || note) && <div className="pero-page-product-description">
      {price && <b>{price}</b>}
      {note && <span>{note}</span>}
    </div>}
    {(store || rated) && <div className="pero-page-product-meta">
      {store && <span className="pero-page-product-store"><StoreMark store={store} mark={storeMark} />{store}</span>}
      {rated && <span className="pero-page-product-rating" title={reviews === undefined ? `${rating} out of 5` :
        `${rating} out of 5, ${reviewCount(reviews)} ratings`}>
        {showReviews ? <RatingStars rating={rating} /> : <span className="pero-page-product-star" aria-hidden="true">★</span>}
        {" "}{formatValue(rating)}{showReviews && reviews !== undefined && ` (${reviewCount(reviews)})`}
      </span>}
    </div>}
  </div>;
}

function ProductLink({ href, label, className, children }: {
  href: string; label: string; className: string; children: ReactNode;
}) {
  return <a className={className} href={href} target="_blank" rel="noopener noreferrer"
    aria-label={label} title={label}>{children}</a>;
}

const productImageHeight = 240;

export function ProductCard({ imageHeight, photos, details, viewLabel = "View", compact, children, ...item }: ProductCardProps): JSX.Element {
  const { title, alt, image, href } = item;
  const first = photos?.[0];
  const photo = first?.src ?? image;
  const media = photos && photos.length > 1 ? <Gallery photos={photos} height={imageHeight ?? productImageHeight} /> :
    photo && <div className="pero-page-product-picture" data-default-size={imageHeight === undefined && !compact || undefined}>
      <Image src={photo} alt={first?.alt ?? alt ?? title} height={imageHeight} fit="cover" ratio={compact ? 1 : undefined} />
    </div>;
  const heading = compact && href ?
    <ProductLink className="pero-page-product-title pero-page-product-stretched" href={href} label={title}>{title}</ProductLink> : undefined;
  return <article className="pero-page-product" data-compact={compact || undefined}>
    {media}
    <div className="pero-page-product-content">
      <ProductSummary item={item} heading={heading} showReviews={!compact} />
      {!compact && <>
        {details && <Properties items={details} />}
        {(children || href) && <div className="pero-page-product-actions">
          {children && <div className="pero-page-product-choice">{children}</div>}
          {href && <ProductLink className="pero-page-product-view pero-page-product-stretched"
            href={href} label={`${viewLabel} ${title}`}>{viewLabel}</ProductLink>}
        </div>}
      </>}
    </div>
  </article>;
}

export interface ProductRowsProps { items: readonly ProductItem[] }
export function ProductRows({ items }: ProductRowsProps): JSX.Element | null {
  if (!items.length) return null;
  return <ul className="pero-page-product-rows" role="list">{items.map((item, index) => {
    const content = <>
      {item.image && <div className="pero-page-product-thumbnail">
        <Image src={item.image} alt={item.alt ?? item.title} ratio={1} fit="cover" />
      </div>}
      <ProductSummary item={item} />
      {item.href && <span className="pero-page-product-chevron" aria-hidden="true" />}
    </>;
    return <li key={index}>{item.href ?
      <ProductLink className="pero-page-product-row" href={item.href} label={item.title}>{content}</ProductLink> :
      <div className="pero-page-product-row">{content}</div>}</li>;
  })}</ul>;
}

export interface PhotoStripItem {
  image: string;
  alt?: string;
  title?: string;
  price?: string;
  note?: string;
  store?: string;
  storeMark?: string;
  rating?: number;
  reviews?: number | string;
  href?: string;
}
export interface PhotoStripProps { items: readonly PhotoStripItem[]; tileWidth?: number; imageHeight?: number }
export function PhotoStrip({ items, tileWidth = 150, imageHeight = tileWidth }: PhotoStripProps): JSX.Element | null {
  if (!items.length) return null;
  return <OverflowX role="region" label="Photos" className="pero-page-photo-scroll">
    <div className="pero-page-photo-strip">
      {items.map(({ title, image, alt, href, price, note, store, storeMark, rating, reviews }, index) => {
        const photo = <Image src={image} alt={alt ?? ""} height={imageHeight} fit="cover" />;
        return <div className="pero-page-photo-tile" key={index} style={{ width: tileWidth }}>
          {title ? <ProductCard title={title} image={image} alt={alt} href={href} price={price} note={note}
            store={store} storeMark={storeMark} rating={rating} reviews={reviews} imageHeight={imageHeight} /> : href ?
            <ProductLink className="pero-page-photo-link" href={href} label={alt || `Open photo ${index + 1}`}>{photo}</ProductLink> : photo}
        </div>;
      })}
    </div>
  </OverflowX>;
}

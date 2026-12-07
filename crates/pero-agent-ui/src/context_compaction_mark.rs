//! Marks for Context Compaction, copied from the affectUI demo SVGs.
//!
//! Row glyphs are the 24px strokes at weight 1.5. App tiles are the demo
//! logos: filled paths for GitHub, Linear, Vercel, Stripe and Notion,
//! weight-1.6 strokes for the tools, and the Slack and Figma color marks.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::context_compaction::Kind;

const GEAR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M15.5 12C15.5 13.933 13.933 15.5 12 15.5C10.067 15.5 8.5 13.933 8.5 12C8.5 10.067 10.067 8.5 12 8.5C13.933 8.5 15.5 10.067 15.5 12Z"/><path d="M21.011 14.0965C21.5329 13.9558 21.7939 13.8854 21.8969 13.7508C22 13.6163 22 13.3998 22 12.9669V11.0332C22 10.6003 22 10.3838 21.8969 10.2493C21.7938 10.1147 21.5329 10.0443 21.011 9.90358C19.0606 9.37759 17.8399 7.33851 18.3433 5.40087C18.4817 4.86799 18.5509 4.60156 18.4848 4.44529C18.4187 4.28902 18.2291 4.18134 17.8497 3.96596L16.125 2.98673C15.7528 2.77539 15.5667 2.66972 15.3997 2.69222C15.2326 2.71472 15.0442 2.90273 14.6672 3.27873C13.208 4.73448 10.7936 4.73442 9.33434 3.27864C8.95743 2.90263 8.76898 2.71463 8.60193 2.69212C8.43489 2.66962 8.24877 2.77529 7.87653 2.98663L6.15184 3.96587C5.77253 4.18123 5.58287 4.28891 5.51678 4.44515C5.45068 4.6014 5.51987 4.86787 5.65825 5.4008C6.16137 7.3385 4.93972 9.37763 2.98902 9.9036C2.46712 10.0443 2.20617 10.1147 2.10308 10.2492C2 10.3838 2 10.6003 2 11.0332V12.9669C2 13.3998 2 13.6163 2.10308 13.7508C2.20615 13.8854 2.46711 13.9558 2.98902 14.0965C4.9394 14.6225 6.16008 16.6616 5.65672 18.5992C5.51829 19.1321 5.44907 19.3985 5.51516 19.5548C5.58126 19.7111 5.77092 19.8188 6.15025 20.0341L7.87495 21.0134C8.24721 21.2247 8.43334 21.3304 8.6004 21.3079C8.76746 21.2854 8.95588 21.0973 9.33271 20.7213C10.7927 19.2644 13.2088 19.2643 14.6689 20.7212C15.0457 21.0973 15.2341 21.2853 15.4012 21.3078C15.5682 21.3303 15.7544 21.2246 16.1266 21.0133L17.8513 20.034C18.2307 19.8187 18.4204 19.711 18.4864 19.5547C18.5525 19.3984 18.4833 19.132 18.3448 18.5991C17.8412 16.6616 19.0609 14.6226 21.011 14.0965Z"/></svg>"##;

const WRENCH: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M20.3584 13.3567C19.1689 14.546 16.9308 14.4998 13.4992 14.4998C11.2914 14.4998 9.50138 12.7071 9.50024 10.4993C9.50024 7.07001 9.454 4.83065 10.6435 3.64138C11.8329 2.45212 12.3583 2.50027 17.6274 2.50027C18.1366 2.49809 18.3929 3.11389 18.0329 3.47394L15.3199 6.18714C14.6313 6.87582 14.6294 7.99233 15.3181 8.68092C16.0068 9.36952 17.1234 9.36959 17.8122 8.68109L20.5259 5.96855C20.886 5.60859 21.5019 5.86483 21.4997 6.37395C21.4997 11.6422 21.5479 12.1675 20.3584 13.3567Z"/><path d="M13.5 14.5L7.32842 20.6716C6.22386 21.7761 4.433 21.7761 3.32843 20.6716C2.22386 19.567 2.22386 17.7761 3.32843 16.6716L9.5 10.5"/><path d="M5.50896 18.5H5.5"/></svg>"##;

const TERMINAL: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 7.5L8.72654 8.55719C9.24218 9.00163 9.5 9.22386 9.5 9.5C9.5 9.77614 9.24218 9.99836 8.72654 10.4428L7.5 11.5"/><path d="M11.5 12.5H15.5"/><path d="M12 21C15.7497 21 17.6246 21 18.9389 20.0451C19.3634 19.7367 19.7367 19.3634 20.0451 18.9389C21 17.6246 21 15.7497 21 12C21 8.25027 21 6.3754 20.0451 5.06107C19.7367 4.6366 19.3634 4.26331 18.9389 3.95491C17.6246 3 15.7497 3 12 3C8.25027 3 6.3754 3 5.06107 3.95491C4.6366 4.26331 4.26331 4.6366 3.95491 5.06107C3 6.3754 3 8.25027 3 12C3 15.7497 3 17.6246 3.95491 18.9389C4.26331 19.3634 4.6366 19.7367 5.06107 20.0451C6.3754 21 8.25027 21 12 21Z"/></svg>"##;

const SEARCH: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M17 17L21 21"/><path d="M19 11C19 6.58172 15.4183 3 11 3C6.58172 3 3 6.58172 3 11C3 15.4183 6.58172 19 11 19C15.4183 19 19 15.4183 19 11Z"/></svg>"##;

const TEST: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2H16"/><path d="M16.2187 13.0044L15.9921 13.6151C15.5219 14.65 14.1115 15.7439 11.7609 14.3182C10.2471 13.4001 8.93663 12.6631 7.9997 13.16L7.21891 13.5412"/><path d="M14.5323 2V8.56602C14.5323 9.27829 14.5323 9.63442 14.6304 9.97222C14.7285 10.31 14.9197 10.612 15.3021 11.216L17.2861 14.35C19.4275 17.7326 20.4982 19.4238 19.7751 20.7119C19.0519 22 17.0317 22 12.9914 22H11.0086C6.96825 22 4.94807 22 4.22495 20.7119C3.50182 19.4238 4.57251 17.7326 6.71389 14.35L8.69792 11.216C9.08029 10.612 9.27148 10.31 9.36961 9.97222C9.46773 9.63442 9.46773 9.27829 9.46773 8.56602V2"/><path d="M15.125 19H15M15.25 19C15.25 19.1381 15.1381 19.25 15 19.25C14.8619 19.25 14.75 19.1381 14.75 19C14.75 18.8619 14.8619 18.75 15 18.75C15.1381 18.75 15.25 18.8619 15.25 19Z"/><path d="M10.125 17H10M10.25 17C10.25 17.1381 10.1381 17.25 10 17.25C9.86193 17.25 9.75 17.1381 9.75 17C9.75 16.8619 9.86193 16.75 10 16.75C10.1381 16.75 10.25 16.8619 10.25 17Z"/></svg>"##;

const EDIT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M16.4249 4.60509L17.4149 3.6151C18.2351 2.79497 19.5648 2.79497 20.3849 3.6151C21.205 4.43524 21.205 5.76493 20.3849 6.58507L19.3949 7.57506M16.4249 4.60509L9.76558 11.2644C9.25807 11.772 8.89804 12.4078 8.72397 13.1041L8 16L10.8959 15.276C11.5922 15.102 12.228 14.7419 12.7356 14.2344L19.3949 7.57506M16.4249 4.60509L19.3949 7.57506"/><path d="M18.9999 13.5C18.9999 16.7875 18.9999 18.4312 18.092 19.5376C17.9258 19.7401 17.7401 19.9258 17.5375 20.092C16.4312 21 14.7874 21 11.4999 21H11C7.22876 21 5.34316 21 4.17159 19.8284C3.00003 18.6569 3 16.7712 3 13V12.5C3 9.21252 3 7.56879 3.90794 6.46244C4.07417 6.2599 4.2599 6.07417 4.46244 5.90794C5.56879 5 7.21252 5 10.5 5"/></svg>"##;

const LAYERS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M8.64298 3.14559L6.93816 3.93362C4.31272 5.14719 3 5.75397 3 6.75C3 7.74603 4.31272 8.35281 6.93817 9.56638L8.64298 10.3544C10.2952 11.1181 11.1214 11.5 12 11.5C12.8786 11.5 13.7048 11.1181 15.357 10.3544L17.0618 9.56638C19.6873 8.35281 21 7.74603 21 6.75C21 5.75397 19.6873 5.14719 17.0618 3.93362L15.357 3.14559C13.7048 2.38186 12.8786 2 12 2C11.1214 2 10.2952 2.38186 8.64298 3.14559Z"/><path d="M20.788 11.0972C20.9293 11.2959 21 11.5031 21 11.7309C21 12.7127 19.6873 13.3109 17.0618 14.5072L15.357 15.284C13.7048 16.0368 12.8786 16.4133 12 16.4133C11.1214 16.4133 10.2952 16.0368 8.64298 15.284L6.93817 14.5072C4.31272 13.3109 3 12.7127 3 11.7309C3 11.5031 3.07067 11.2959 3.212 11.0972"/><path d="M20.3767 16.2661C20.7922 16.5971 21 16.927 21 17.3176C21 18.2995 19.6873 18.8976 17.0618 20.0939L15.357 20.8707C13.7048 21.6236 12.8786 22 12 22C11.1214 22 10.2952 21.6236 8.64298 20.8707L6.93817 20.0939C4.31272 18.8976 3 18.2995 3 17.3176C3 16.927 3.20778 16.5971 3.62334 16.2661"/></svg>"##;

const APP_TERMINAL: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 7.5L8.72654 8.55719C9.24218 9.00163 9.5 9.22386 9.5 9.5C9.5 9.77614 9.24218 9.99836 8.72654 10.4428L7.5 11.5"/><path d="M11.5 12.5H15.5"/><path d="M12 21C15.7497 21 17.6246 21 18.9389 20.0451C19.3634 19.7367 19.7367 19.3634 20.0451 18.9389C21 17.6246 21 15.7497 21 12C21 8.25027 21 6.3754 20.0451 5.06107C19.7367 4.6366 19.3634 4.26331 18.9389 3.95491C17.6246 3 15.7497 3 12 3C8.25027 3 6.3754 3 5.06107 3.95491C4.6366 4.26331 4.26331 4.6366 3.95491 5.06107C3 6.3754 3 8.25027 3 12C3 15.7497 3 17.6246 3.95491 18.9389C4.26331 19.3634 4.6366 19.7367 5.06107 20.0451C6.3754 21 8.25027 21 12 21Z"/></svg>"##;

const APP_FOLDER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M8 7H16.75C18.8567 7 19.91 7 20.6667 7.50559C20.9943 7.72447 21.2755 8.00572 21.4944 8.33329C22 9.08996 22 10.1433 22 12.25C22 15.7612 22 17.5167 21.1573 18.7779C20.7926 19.3238 20.3238 19.7926 19.7779 20.1573C18.5167 21 16.7612 21 13.25 21H12C7.28595 21 4.92893 21 3.46447 19.5355C2 18.0711 2 15.714 2 11V7.94427C2 6.1278 2 5.21956 2.38032 4.53806C2.65142 4.05227 3.05227 3.65142 3.53806 3.38032C4.21956 3 5.1278 3 6.94427 3C8.10802 3 8.6899 3 9.19926 3.19101C10.3622 3.62712 10.8418 4.68358 11.3666 5.73313L12 7"/></svg>"##;

const APP_CODE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M17 8L18.8398 9.85008C19.6133 10.6279 20 11.0168 20 11.5C20 11.9832 19.6133 12.3721 18.8398 13.1499L17 15"/><path d="M7 8L5.16019 9.85008C4.38673 10.6279 4 11.0168 4 11.5C4 11.9832 4.38673 12.3721 5.16019 13.1499L7 15"/><path d="M14.5 4L9.5 20"/></svg>"##;

const APP_TEST: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2H16"/><path d="M16.2187 13.0044L15.9921 13.6151C15.5219 14.65 14.1115 15.7439 11.7609 14.3182C10.2471 13.4001 8.93663 12.6631 7.9997 13.16L7.21891 13.5412"/><path d="M14.5323 2V8.56602C14.5323 9.27829 14.5323 9.63442 14.6304 9.97222C14.7285 10.31 14.9197 10.612 15.3021 11.216L17.2861 14.35C19.4275 17.7326 20.4982 19.4238 19.7751 20.7119C19.0519 22 17.0317 22 12.9914 22H11.0086C6.96825 22 4.94807 22 4.22495 20.7119C3.50182 19.4238 4.57251 17.7326 6.71389 14.35L8.69792 11.216C9.08029 10.612 9.27148 10.31 9.36961 9.97222C9.46773 9.63442 9.46773 9.27829 9.46773 8.56602V2"/><path d="M15.125 19H15M15.25 19C15.25 19.1381 15.1381 19.25 15 19.25C14.8619 19.25 14.75 19.1381 14.75 19C14.75 18.8619 14.8619 18.75 15 18.75C15.1381 18.75 15.25 18.8619 15.25 19Z"/><path d="M10.125 17H10M10.25 17C10.25 17.1381 10.1381 17.25 10 17.25C9.86193 17.25 9.75 17.1381 9.75 17C9.75 16.8619 9.86193 16.75 10 16.75C10.1381 16.75 10.25 16.8619 10.25 17Z"/></svg>"##;

const APP_GLOBE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M8 12C8 18 12 22 12 22C12 22 16 18 16 12C16 6 12 2 12 2C12 2 8 6 8 12Z"/><path d="M21 15H3"/><path d="M21 9H3"/></svg>"##;

const APP_DB: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12C3 7.75736 3 5.63604 4.31802 4.31802C5.63604 3 7.75736 3 12 3C16.2426 3 18.364 3 19.682 4.31802C21 5.63604 21 7.75736 21 12C21 16.2426 21 18.364 19.682 19.682C18.364 21 16.2426 21 12 21C7.75736 21 5.63604 21 4.31802 19.682C3 18.364 3 16.2426 3 12Z"/><path d="M3 12H21"/><path d="M11 7.5L17 7.5"/><path d="M7.125 7.5H7M7.25 7.5C7.25 7.63807 7.13807 7.75 7 7.75C6.86193 7.75 6.75 7.63807 6.75 7.5C6.75 7.36193 6.86193 7.25 7 7.25C7.13807 7.25 7.25 7.36193 7.25 7.5Z"/><path d="M11 16.5L17 16.5"/><path d="M7.125 16.5H7M7.25 16.5C7.25 16.6381 7.13807 16.75 7 16.75C6.86193 16.75 6.75 16.6381 6.75 16.5C6.75 16.3619 6.86193 16.25 7 16.25C7.13807 16.25 7.25 16.3619 7.25 16.5Z"/></svg>"##;

const APP_BOOK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M7.99978 3.5H6.60021C4.43183 3.5 3.34764 3.5 2.67399 4.17362C2.00034 4.84724 2.00029 5.93144 2.00021 8.09982L2 13.3998C1.99992 15.5684 1.99987 16.6526 2.67353 17.3263C3.34719 18 4.43146 18 6.6 18H8.95042C10.4329 18 11.7092 19.0464 11.9999 20.5V5.5C11.0556 4.24097 9.99989 3.5 7.99978 3.5Z"/><path d="M16.0001 3.5H17.3997C19.5681 3.5 20.6523 3.5 21.3259 4.17362C21.9996 4.84724 21.9996 5.93144 21.9997 8.09982L21.9999 13.3998C22 15.5684 22 16.6526 21.3264 17.3263C20.6527 18 19.5684 18 17.3999 18H15.0495C13.567 18 12.2907 19.0464 12 20.5V5.5C12.9443 4.24097 14 3.5 16.0001 3.5Z"/></svg>"##;

const GITHUB: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"/></svg>"##;

const LINEAR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#5E6AD2" d="M2.886 4.18A11.982 11.982 0 0 1 11.99 0C18.624 0 24 5.376 24 12.009c0 3.64-1.62 6.903-4.18 9.105L2.887 4.18ZM1.817 5.626l16.556 16.556c-.524.33-1.075.62-1.65.866L.951 7.277c.247-.575.537-1.126.866-1.65ZM.322 9.163l14.515 14.515c-.71.172-1.443.282-2.195.322L0 11.358a12 12 0 0 1 .322-2.195Zm-.17 4.862 9.823 9.824a12.02 12.02 0 0 1-9.824-9.824Z"/></svg>"##;

const VERCEL: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#000000" d="m12 1.608 12 20.784H0Z"/></svg>"##;

const STRIPE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#635BFF" d="M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z"/></svg>"##;

const NOTION: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z"/></svg>"##;

const PAGE: &str = "M3 1.25h6.6l4.15 4.15V17.5a1.25 1.25 0 0 1-1.25 1.25H3A1.25 1.25 0 0 1 1.75 17.5v-15A1.25 1.25 0 0 1 3 1.25Z";
const FOLD: &str = "M9.6 1.25v3.2a.95.95 0 0 0 .95.95h3.2Z";

const SLACK_PARTS: [(&str, u32); 4] = [
    ("M5.04 15.17a2.53 2.53 0 0 1-2.52 2.52A2.53 2.53 0 0 1 0 15.17a2.53 2.53 0 0 1 2.52-2.53h2.52zm1.27 0a2.53 2.53 0 0 1 2.53-2.53 2.53 2.53 0 0 1 2.52 2.53v6.31A2.53 2.53 0 0 1 8.84 24a2.53 2.53 0 0 1-2.53-2.52z", 0xe01e5aff),
    ("M8.84 5.04a2.53 2.53 0 0 1-2.53-2.52A2.53 2.53 0 0 1 8.84 0a2.53 2.53 0 0 1 2.52 2.52v2.52zm0 1.27a2.53 2.53 0 0 1 2.52 2.53 2.53 2.53 0 0 1-2.52 2.52H2.52A2.53 2.53 0 0 1 0 8.84a2.53 2.53 0 0 1 2.52-2.53z", 0x36c5f0ff),
    ("M18.96 8.84a2.53 2.53 0 0 1 2.52-2.53A2.53 2.53 0 0 1 24 8.84a2.53 2.53 0 0 1-2.52 2.52h-2.52zm-1.27 0a2.53 2.53 0 0 1-2.53 2.52 2.53 2.53 0 0 1-2.52-2.52V2.52A2.53 2.53 0 0 1 15.16 0a2.53 2.53 0 0 1 2.53 2.52z", 0x2eb67dff),
    ("M15.16 18.96a2.53 2.53 0 0 1 2.53 2.52A2.53 2.53 0 0 1 15.16 24a2.53 2.53 0 0 1-2.52-2.52v-2.52zm0-1.27a2.53 2.53 0 0 1-2.52-2.53 2.53 2.53 0 0 1 2.52-2.52h6.32A2.53 2.53 0 0 1 24 15.16a2.53 2.53 0 0 1-2.52 2.53z", 0xecb22eff),
];

const FIGMA_PARTS: [(&str, u32); 5] = [
    ("M19 28.5a9.5 9.5 0 1 1 19 0 9.5 9.5 0 0 1-19 0Z", 0x1abcfeff),
    ("M0 47.5A9.5 9.5 0 0 1 9.5 38H19v9.5a9.5 9.5 0 1 1-19 0Z", 0x0acf83ff),
    ("M19 0v19h9.5a9.5 9.5 0 1 0 0-19H19Z", 0xff7262ff),
    ("M0 9.5A9.5 9.5 0 0 0 9.5 19H19V0H9.5A9.5 9.5 0 0 0 0 9.5Z", 0xf24e1eff),
    ("M0 28.5A9.5 9.5 0 0 0 9.5 38H19V19H9.5A9.5 9.5 0 0 0 0 28.5Z", 0xa259ffff),
];


const USER: [bool; 9] = [true; 9];
const DELAYS: [u32; 9] = [0, 120, 240, 120, 240, 360, 240, 360, 480];

#[derive(Clone, Copy)]
struct Art {
    name: &'static str,
    draw: fn(Hsla, Hsla) -> AnyElement,
}

const APPS: [Art; 14] = [
    Art { name: "GitHub", draw: draw_github },
    Art { name: "Linear", draw: draw_linear },
    Art { name: "Vercel", draw: draw_vercel },
    Art { name: "Terminal", draw: draw_terminal },
    Art { name: "File system", draw: draw_folder },
    Art { name: "Code search", draw: draw_code },
    Art { name: "Test runner", draw: draw_test },
    Art { name: "Browser", draw: draw_globe },
    Art { name: "Postgres", draw: draw_db },
    Art { name: "Stripe", draw: draw_stripe },
    Art { name: "Slack", draw: draw_slack },
    Art { name: "Notion", draw: draw_notion },
    Art { name: "Figma", draw: draw_figma },
    Art { name: "Docs search", draw: draw_book },
];

pub(crate) fn row_icon(kind: Kind, label: &str, color: u32) -> AnyElement {
    match kind {
        Kind::User => slot(pixels(USER, 0x000000e0, None)),
        Kind::Assistant => slot(pixels(agent_cells(), color, None)),
        Kind::File => doc(label),
        Kind::System => slot(icon(GEAR, color)),
        Kind::Tools => slot(icon(WRENCH, color)),
        Kind::Summary => slot(icon(LAYERS, color)),
        Kind::Tool => slot(icon(tool_svg(label), color)),
    }
}

pub(crate) fn busy_mark(ms: u32) -> AnyElement {
    pixels(agent_cells(), 0x0060e2c7, Some(ms))
}

pub(crate) fn app_row(card: Hsla, ink: Hsla, text: Hsla, muted: Hsla) -> AnyElement {
    let mut row = div().flex_none().ml(px(-5.)).flex().items_center();
    for (index, art) in APPS.iter().take(3).enumerate() {
        row = row.child(tile((art.draw)(ink, text), index > 0, true, card));
    }
    row.child(
        div()
            .ml(px(4.))
            .h(px(18.))
            .flex()
            .items_center()
            .line_height(px(18.))
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(muted)
            .font_features(nums())
            .child(format!("+{}", APPS.len().saturating_sub(3))),
    )
    .into_any_element()
}

pub(crate) fn tool_grid(card: Hsla, ink: Hsla, text: Hsla, label: Hsla) -> AnyElement {
    let mut grid = div().w_full().grid().grid_cols(2).gap_x(px(10.)).gap_y(px(6.));
    for art in APPS {
        grid = grid.child(
            div()
                .w_full()
                .h(px(22.))
                .flex()
                .items_center()
                .gap(px(7.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(label)
                .child(tile((art.draw)(ink, text), false, false, card))
                .child(clip().flex_1().child(art.name)),
        );
    }
    grid.into_any_element()
}

pub(crate) fn sheen(ms: u32, width: f32, color: u32, edge: f32) -> AnyElement {
    let band = (width * 0.6).max(8.);
    let travel = bez((ms % 1_300) as f32 / 1_300., [0.42, 0., 0.58, 1.]);
    let left = -0.6 * width + travel * 1.6 * width;
    let ink = hue(color);
    let blank = band * edge;
    let fade = band * (0.5 - edge);
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(left))
        .w(px(band))
        .flex()
        .child(div().w(px(blank)).h_full())
        .child(
            div().w(px(fade)).h_full().bg(linear_gradient(
                100.,
                linear_color_stop(ink.opacity(0.), 0.),
                linear_color_stop(ink, 1.),
            )),
        )
        .child(
            div().w(px(fade)).h_full().bg(linear_gradient(
                100.,
                linear_color_stop(ink, 0.),
                linear_color_stop(ink.opacity(0.), 1.),
            )),
        )
        .child(div().w(px(blank)).h_full())
        .into_any_element()
}

fn draw_github(ink: Hsla, _: Hsla) -> AnyElement {
    sized(GITHUB, 11., ink)
}
fn draw_linear(_: Hsla, _: Hsla) -> AnyElement {
    sized(LINEAR, 11., hue(0x5e6ad2ff))
}
fn draw_vercel(_: Hsla, _: Hsla) -> AnyElement {
    sized(VERCEL, 11., hue(0x000000ff))
}
fn draw_terminal(_: Hsla, text: Hsla) -> AnyElement {
    sized(APP_TERMINAL, 12., text)
}
fn draw_folder(_: Hsla, text: Hsla) -> AnyElement {
    sized(APP_FOLDER, 12., text)
}
fn draw_code(_: Hsla, text: Hsla) -> AnyElement {
    sized(APP_CODE, 12., text)
}
fn draw_test(_: Hsla, text: Hsla) -> AnyElement {
    sized(APP_TEST, 12., text)
}
fn draw_globe(_: Hsla, text: Hsla) -> AnyElement {
    sized(APP_GLOBE, 12., text)
}
fn draw_db(_: Hsla, text: Hsla) -> AnyElement {
    sized(APP_DB, 12., text)
}
fn draw_stripe(_: Hsla, _: Hsla) -> AnyElement {
    sized(STRIPE, 11., hue(0x635bffff))
}
fn draw_slack(_: Hsla, _: Hsla) -> AnyElement {
    layers("0 0 24 24", &SLACK_PARTS, 12.)
}
fn draw_notion(ink: Hsla, _: Hsla) -> AnyElement {
    sized(NOTION, 11., ink)
}
fn draw_figma(_: Hsla, _: Hsla) -> AnyElement {
    layers("0 0 38 57", &FIGMA_PARTS, 12.)
}
fn draw_book(_: Hsla, text: Hsla) -> AnyElement {
    sized(APP_BOOK, 12., text)
}

fn tile(child: AnyElement, overlap: bool, ring: bool, card: Hsla) -> AnyElement {
    let edge = BoxShadow::new(px(0.), px(0.), hue(0x0000001a)).spread_radius(px(0.5)).inset();
    let mut shadow = vec![edge];
    if ring {
        shadow.insert(0, BoxShadow::new(px(0.), px(0.), card).spread_radius(px(1.5)));
    }
    let mut el = div()
        .size(px(18.))
        .flex_shrink_0()
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .bg(card)
        .shadow(shadow)
        .child(child);
    if overlap {
        el = el.ml(px(-4.));
    }
    el.into_any_element()
}

fn icon(data: &str, color: u32) -> AnyElement {
    sized(data, 16., hue(color))
}

fn sized(data: &str, size: f32, color: Hsla) -> AnyElement {
    svg().data(data.as_bytes()).size(px(size)).flex_shrink_0().text_color(color).into_any_element()
}

/// GPUI paints an SVG as one tinted mask, so a multi-color mark is one mask per path.
fn layers(view_box: &str, parts: &[(&str, u32)], size: f32) -> AnyElement {
    let mut pile = div().relative().size(px(size)).flex_shrink_0();
    for (path, color) in parts {
        let data = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view_box}"><path fill="currentColor" d="{path}"/></svg>"#
        );
        pile = pile.child(
            div().absolute().top_0().left_0().size(px(size)).child(
                svg().data(data.as_bytes()).size(px(size)).flex_shrink_0().text_color(hue(*color)),
            ),
        );
    }
    pile.into_any_element()
}

fn tool_svg(label: &str) -> &'static str {
    let text = label.to_ascii_lowercase();
    if text.contains("search") || text.contains("grep") || text.contains("find") || text.contains("lookup") {
        SEARCH
    } else if text.contains("test") || text.contains("spec") || text.contains("check") {
        TEST
    } else if text.contains("edit") || text.contains("write") || text.contains("patch")
        || text.contains("apply")
        || text.contains("replace")
    {
        EDIT
    } else {
        TERMINAL
    }
}

fn slot(child: AnyElement) -> AnyElement {
    div().w(px(16.)).h(px(20.)).flex_shrink_0().flex().items_center().justify_center().child(child).into_any_element()
}

fn pixels(cells: [bool; 9], color: u32, pulse_at: Option<u32>) -> AnyElement {
    let mut grid = div().w(px(16.)).h(px(16.)).flex_shrink_0().flex().flex_col().items_center().justify_center().gap(px(1.5));
    for row in 0..3 {
        let mut line = div().flex().gap(px(1.5));
        for col in 0..3 {
            let index = row * 3 + col;
            let op = if !cells[index] {
                0.
            } else if let Some(ms) = pulse_at {
                cell_pulse(ms, DELAYS[index])
            } else {
                1.
            };
            line = line.child(div().size(px(3.)).rounded(px(0.75)).bg(hue(color)).opacity(op));
        }
        grid = grid.child(line);
    }
    grid.into_any_element()
}

fn agent_cells() -> [bool; 9] {
    let mut hash: u32 = 0;
    for byte in b"agent" {
        hash = hash.wrapping_mul(31).wrapping_add(*byte as u32);
    }
    for step in 0..64u32 {
        let bits = (hash >> (step % 26)) & 63;
        let mut cells = [false; 9];
        let mut on = 0u32;
        for index in 0..3u32 {
            let left = (bits >> (index * 2)) & 1 == 1;
            let right = (bits >> (index * 2 + 1)) & 1 == 1;
            cells[index as usize * 3] = left;
            cells[index as usize * 3 + 1] = right;
            cells[index as usize * 3 + 2] = left;
            on += u32::from(left) + u32::from(right) + u32::from(left);
        }
        if on >= 5 {
            return cells;
        }
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}

fn cell_pulse(ms: u32, delay: u32) -> f32 {
    if ms < delay {
        return 1.;
    }
    let phase = ((ms - delay) % 1_200) as f32 / 1_200.;
    let ease = [0.42, 0., 0.58, 1.];
    if phase < 0.5 {
        1. - 0.8 * bez(phase / 0.5, ease)
    } else {
        0.2 + 0.8 * bez((phase - 0.5) / 0.5, ease)
    }
}

fn doc(label: &str) -> AnyElement {
    let (ext, color) = ext_of(label);
    let size = if ext.chars().count() > 3 { 3.6 } else { 4.6 };
    div()
        .relative()
        .w(px(16.))
        .h(px(20.))
        .flex_shrink_0()
        .shadow(vec![BoxShadow::new(px(0.), px(0.5), hue(0x0000001a)).blur_radius(px(0.5))])
        .child(page(PAGE, true, 0xffffffff))
        .child(page(FOLD, true, 0xececefff))
        .child(page(PAGE, false, 0x00000033))
        .child(page(FOLD, false, 0x00000033))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(11.4))
                .h(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(size))
                .line_height(px(6.))
                .text_center()
                .font_weight(FontWeight::BOLD)
                .text_color(hue(color))
                .child(ext),
        )
        .into_any_element()
}

fn page(path: &str, fill: bool, color: u32) -> AnyElement {
    let data = if fill {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 20"><path fill="currentColor" d="{path}"/></svg>"#)
    } else {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 20" fill="none"><path d="{path}" stroke="currentColor" stroke-width="0.75" stroke-linejoin="round"/></svg>"#
        )
    };
    div().absolute().top_0().left_0().w(px(16.)).h(px(20.)).child(
        svg().data(data.as_bytes()).w(px(16.)).h(px(20.)).flex_shrink_0().text_color(hue(color)),
    ).into_any_element()
}

fn ext_of(label: &str) -> (String, u32) {
    let name = label.trim();
    let Some(dot) = name.rfind('.') else {
        return ("DOC".into(), 0x00000080);
    };
    let raw = &name[dot + 1..];
    if raw.is_empty() || raw.len() > 5 || !raw.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return ("DOC".into(), 0x00000080);
    }
    let shown: String = raw.chars().take(4).collect();
    (shown.to_ascii_uppercase(), ext_color(&raw.to_ascii_lowercase()))
}

fn ext_color(ext: &str) -> u32 {
    match ext {
        "ts" | "tsx" => 0x0070d6ff,
        "js" | "jsx" | "mjs" => 0xb25e00ff,
        "css" | "scss" => 0x8a3fd1ff,
        "html" | "rs" => 0xd9661aff,
        "py" => 0x0f8a7cff,
        "go" => 0x0a87b8ff,
        "sql" => 0xc42a7eff,
        "pdf" => 0xc4320aff,
        "csv" | "xlsx" => 0x1e8a4fff,
        _ => 0x00000080,
    }
}

fn clip() -> Div {
    div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn bez(t: f32, ease: [f32; 4]) -> f32 {
    let t = t.clamp(0., 1.);
    let (x1, y1, x2, y2) = (ease[0], ease[1], ease[2], ease[3]);
    let mut u = t;
    for _ in 0..5 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}

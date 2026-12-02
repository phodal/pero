//! Tool and agent marks for the Agent Monitor preview.
//! SVG paths from the affectUI demo, drawn with PathBuilder.
//! Curves use cubic_bezier_to. Arc commands are split into cubics.
//! Paint adds the canvas bounds origin.

use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Mark {
    Read,
    Search,
    Edit,
    Run,
    Think,
    Web,
    Fold,
    Pause,
    Play,
    Close,
    Check,
    Warn,
    External,
    Retry,
    Claude,
    OpenAi,
    GitHub,
    Notion,
    Slack,
    Linear,
    Drive,
}

pub(super) fn owns_color(mark: Mark) -> bool {
    matches!(
        mark,
        Mark::Claude
            | Mark::OpenAi
            | Mark::GitHub
            | Mark::Notion
            | Mark::Slack
            | Mark::Linear
            | Mark::Drive
    )
}

pub(super) fn mark(kind: Mark, ink: Hsla, size: f32, brand: bool) -> impl IntoElement {
    icon(kind, ink, size, brand, 1.4)
}

pub(super) fn mark_w(
    kind: Mark,
    ink: Hsla,
    size: f32,
    brand: bool,
    weight: f32,
) -> impl IntoElement {
    icon(kind, ink, size, brand, weight)
}

fn icon(kind: Mark, ink: Hsla, size: f32, brand: bool, weight: f32) -> impl IntoElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_mark(kind, ink, brand, weight, bounds, window),
    )
    .w(px(size))
    .h(px(size))
}

const CLAUDE: &str = "M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z";
const OPENAI: &str = "M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z";
const NOTION: &str = "M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z";
const GITHUB: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
const LINEAR: &str = "M2.886 4.18A11.982 11.982 0 0 1 11.99 0C18.624 0 24 5.376 24 12.009c0 3.64-1.62 6.903-4.18 9.105L2.887 4.18ZM1.817 5.626l16.556 16.556c-.524.33-1.075.62-1.65.866L.951 7.277c.247-.575.537-1.126.866-1.65ZM.322 9.163l14.515 14.515c-.71.172-1.443.282-2.195.322L0 11.358a12 12 0 0 1 .322-2.195Zm-.17 4.862 9.823 9.824a12.02 12.02 0 0 1-9.824-9.824Z";
const DRIVE: &str = "M12.01 1.485c-2.082 0-3.754.02-3.743.047.01.02 1.708 3.001 3.774 6.62l3.76 6.574h3.76c2.081 0 3.753-.02 3.742-.047-.005-.02-1.708-3.001-3.775-6.62l-3.76-6.574zm-4.76 1.73a789.828 789.861 0 0 0-3.63 6.319L0 15.868l1.89 3.298 1.885 3.297 3.62-6.335 3.618-6.33-1.88-3.287C8.1 4.704 7.255 3.22 7.25 3.214zm2.259 12.653-.203.348c-.114.198-.96 1.672-1.88 3.287a423.93 423.948 0 0 1-1.698 2.97c-.01.026 3.24.042 7.222.042h7.244l1.796-3.157c.992-1.734 1.85-3.23 1.906-3.323l.104-.167h-7.249z";
const SLACK_0: &str = "M18.3549 10.4784C15.4713 10.4784 13.1157 8.12279 13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V10.4784H18.3549Z";
const SLACK_1: &str = "M18.3575 13.12C21.2411 13.12 23.5967 15.4756 23.5967 18.3592C23.5967 21.2428 21.2411 23.5984 18.3575 23.5984H5.2392C2.35561 23.5984 0 21.2428 0 18.3592C0 15.4756 2.35561 13.12 5.2392 13.12H18.3575Z";
const SLACK_2: &str = "M13.1244 18.3592C13.1244 15.4756 15.48 13.12 18.3636 13.12C21.2472 13.12 23.6028 15.4756 23.6028 18.3592C23.6028 21.2428 21.2472 23.5984 18.3636 23.5984H13.1244V18.3592Z";
const SLACK_3: &str = "M10.4785 18.3575C10.4785 21.2411 8.12286 23.5967 5.23927 23.5967C2.35568 23.5967 7.4362e-05 21.2411 7.4362e-05 18.3575V5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0C8.12286 0 10.4785 2.35561 10.4785 5.2392V18.3575Z";
const SLACK_4: &str = "M10.4784 5.2392C10.4784 8.12279 8.12279 10.4784 5.2392 10.4784C2.35561 10.4784 0 8.12279 0 5.2392C0 2.35561 2.35561 0 5.2392 0H10.4784V5.2392Z";
const SLACK_5: &str = "M13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V18.3575C23.5941 21.2411 21.2385 23.5967 18.3549 23.5967C15.4713 23.5967 13.1157 21.2411 13.1157 18.3575V5.2392Z";
const SLACK_6: &str = "M5.23927 13.1157C8.12286 13.1157 10.4785 15.4713 10.4785 18.3549C10.4785 21.2385 8.12286 23.5941 5.23927 23.5941C2.35568 23.5941 7.4362e-05 21.2385 7.4362e-05 18.3549V13.1157H5.23927Z";
const SLACK_7: &str = "M5.23927 10.4784C2.35568 10.4784 7.4362e-05 8.12279 7.4362e-05 5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0H18.3576C21.2412 0 23.5968 2.35561 23.5968 5.2392C23.5968 8.12279 21.2412 10.4784 18.3576 10.4784H5.23927Z";

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn paint_mark(
    kind: Mark,
    ink: Hsla,
    brand: bool,
    weight: f32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let tone = |hex: u32| if brand { hue(hex) } else { ink };
    match kind {
        Mark::Read => {
            stroke_d("M4 1.75h5.25L12 4.5v9.75H4z", bounds, ink, weight, window);
            stroke_d(
                "M9 1.75V4.75h3M6.25 8h3.5M6.25 10.5h3.5",
                bounds,
                ink,
                weight,
                window,
            );
        }
        Mark::Search => {
            stroke_circle(7.25, 7.25, 4.25, bounds, ink, weight, window);
            stroke_d("m10.5 10.5 3.25 3.25", bounds, ink, weight, window);
        }
        Mark::Edit => {
            stroke_d("M10.75 2.75 13.25 5.25 6 12.5H3.5V10z", bounds, ink, weight, window);
            stroke_d("m9.25 4.25 2.5 2.5", bounds, ink, weight, window);
        }
        Mark::Run => {
            stroke_round_rect(1.75, 2.75, 12.5, 10.5, 2., bounds, ink, weight, window);
            stroke_d("m4.75 6.25 2 1.75-2 1.75M8.5 10h2.75", bounds, ink, weight, window);
        }
        Mark::Think => stroke_d(
            "M8 1.75c.4 3.1 1.6 4.4 4.75 4.75-3.15.35-4.35 1.65-4.75 4.75-.4-3.1-1.6-4.4-4.75-4.75C6.4 6.15 7.6 4.85 8 1.75z",
            bounds,
            ink,
            weight,
            window,
        ),
        Mark::Web => {
            stroke_circle(8., 8., 6.25, bounds, ink, weight, window);
            stroke_d(
                "M1.75 8h12.5M8 1.75c1.75 1.9 2.6 4 2.6 6.25S9.75 12.35 8 14.25C6.25 12.35 5.4 10.25 5.4 8S6.25 3.65 8 1.75z",
                bounds,
                ink,
                weight,
                window,
            );
        }
        Mark::Fold => stroke_d("m5 3 3 3 3-3M5 13l3-3 3 3", bounds, ink, weight, window),
        Mark::Pause => stroke_d("M6 4v8M10 4v8", bounds, ink, weight, window),
        Mark::Play => stroke_d("M5.5 3.75v8.5L12 8z", bounds, ink, weight, window),
        Mark::Close => stroke_d("m5 5 6 6M11 5l-6 6", bounds, ink, weight, window),
        Mark::Check => stroke_d("m3.75 8.25 2.75 2.75 5.75-6", bounds, ink, weight, window),
        Mark::Warn => {
            stroke_d(
                "M7.13 2.5a1 1 0 0 1 1.74 0l5.5 9.75a1 1 0 0 1-.87 1.5H2.5a1 1 0 0 1-.87-1.5z",
                bounds,
                ink,
                weight,
                window,
            );
            stroke_d("M8 6.25v3M8 11.5v.25", bounds, ink, weight, window);
        }
        Mark::External => stroke_d("M5.5 10.5 10.75 5.25M6 5h4.75v4.75", bounds, ink, weight, window),
        Mark::Retry => stroke_d(
            "M3.25 8a4.75 4.75 0 1 0 1.4-3.35M3.25 2.75v2.5h2.5",
            bounds,
            ink,
            weight,
            window,
        ),
        Mark::Claude => fill_d(
            CLAUDE,
            bounds,
            1200.,
            1200.,
            0.,
            0.,
            tone(0xd97757ff),
            window,
        ),
        Mark::OpenAi => fill_d(OPENAI, bounds, 24., 24., 0., 0., ink, window),
        Mark::GitHub => fill_d(GITHUB, bounds, 24., 24., 0., 0., ink, window),
        Mark::Notion => fill_d(NOTION, bounds, 24., 24., 0., 0., ink, window),
        Mark::Linear => fill_d(LINEAR, bounds, 24., 24., 0., 0., tone(0x5e6ad2ff), window),
        Mark::Drive => fill_d(DRIVE, bounds, 24., 24., 0., 0., tone(0x1fa463ff), window),
        Mark::Slack => {
            let c = [
                0x36c5f0ff, 0x36c5f0ff, 0x2eb67dff, 0x2eb67dff, 0xe01e5aff, 0xe01e5aff, 0xecb22eff,
                0xecb22eff,
            ];
            let o = [
                (0., 0.),
                (0., 0.),
                (26.28, 0.),
                (26.28, 0.),
                (0., 26.28),
                (0., 26.28),
                (26.28, 26.28),
                (26.28, 26.28),
            ];
            let d = [
                SLACK_0, SLACK_1, SLACK_2, SLACK_3, SLACK_4, SLACK_5, SLACK_6, SLACK_7,
            ];
            for i in 0..8 {
                fill_d(
                    d[i],
                    bounds,
                    49.883,
                    49.877,
                    o[i].0,
                    o[i].1,
                    tone(c[i]),
                    window,
                );
            }
        }
    }
}

fn stroke_d(d: &str, bounds: Bounds<Pixels>, color: Hsla, weight: f32, window: &mut Window) {
    let (ox, oy, sx, sy) = fit(bounds, 16., 16.);
    let mut path = pen(weight * sx);
    trace(&mut path, d, &|x, y| {
        point(px(ox + x * sx), px(oy + y * sy))
    });
    paint(path, color, window);
}

fn fill_d(
    d: &str,
    bounds: Bounds<Pixels>,
    vw: f32,
    vh: f32,
    tx: f32,
    ty: f32,
    color: Hsla,
    window: &mut Window,
) {
    let (ox, oy, sx, sy) = fit(bounds, vw, vh);
    let mut path = fill_pen();
    trace(&mut path, d, &|x, y| {
        point(px(ox + (x + tx) * sx), px(oy + (y + ty) * sy))
    });
    paint(path, color, window);
}

fn stroke_circle(
    cx: f32,
    cy: f32,
    r: f32,
    bounds: Bounds<Pixels>,
    color: Hsla,
    weight: f32,
    window: &mut Window,
) {
    let (ox, oy, sx, sy) = fit(bounds, 16., 16.);
    let at = |x: f32, y: f32| point(px(ox + x * sx), px(oy + y * sy));
    let mut path = pen(weight * sx);
    circle(&mut path, cx, cy, r, &at);
    paint(path, color, window);
}

fn stroke_round_rect(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    bounds: Bounds<Pixels>,
    color: Hsla,
    weight: f32,
    window: &mut Window,
) {
    let (ox, oy, sx, sy) = fit(bounds, 16., 16.);
    let at = |px0: f32, py: f32| point(px(ox + px0 * sx), px(oy + py * sy));
    let mut path = pen(weight * sx);
    round_rect(&mut path, x, y, w, h, r, &at);
    paint(path, color, window);
}

fn fit(bounds: Bounds<Pixels>, vw: f32, vh: f32) -> (f32, f32, f32, f32) {
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);
    let sx = f32::from(bounds.size.width) / vw;
    let sy = f32::from(bounds.size.height) / vh;
    (ox, oy, sx, sy)
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn fill_pen() -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(ref mut opt) = path.style {
        opt.fill_rule = FillRule::NonZero;
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn circle(
    path: &mut PathBuilder,
    cx: f32,
    cy: f32,
    r: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let k = r * 0.552_284_8;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.close();
}

fn round_rect(
    path: &mut PathBuilder,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let k = r * 0.552_284_8;
    path.move_to(at(x + r, y));
    path.line_to(at(x + w - r, y));
    let (cx, cy) = (x + w - r, y + r);
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.line_to(at(x + w, y + h - r));
    let (cx, cy) = (x + w - r, y + h - r);
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.line_to(at(x + r, y + h));
    let (cx, cy) = (x + r, y + h - r);
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.line_to(at(x, y + r));
    let (cx, cy) = (x + r, y + r);
    path.cubic_bezier_to(at(cx, cy - r), at(cx - k, cy - r), at(cx - r, cy - k));
    path.close();
}

fn trace(path: &mut PathBuilder, d: &str, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let b = d.as_bytes();
    let mut i = 0;
    let mut cmd = b'M';
    let mut cx = 0.;
    let mut cy = 0.;
    let mut sx = 0.;
    let mut sy = 0.;
    let mut lx = 0.;
    let mut ly = 0.;
    let mut prev = b' ';
    let mut guard = 0;
    while i < b.len() && guard < 8000 {
        guard += 1;
        let before = i;
        i = skip(b, i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
        }
        let rel = cmd.is_ascii_lowercase();
        let cubic = matches!(prev, b'C' | b'c' | b'S' | b's');
        match cmd {
            b'M' | b'm' => {
                let Some((x, y, n)) = read2(b, i) else { break };
                i = n;
                if rel {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                path.move_to(at(cx, cy));
                sx = cx;
                sy = cy;
                lx = cx;
                ly = cy;
                while let Some((x, y, n)) = read2(b, i) {
                    i = n;
                    if rel {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                while let Some((x, y, n)) = read2(b, i) {
                    i = n;
                    if rel {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'H' | b'h' => {
                while let Some((x, n)) = read1(b, i) {
                    i = n;
                    cx = if rel { cx + x } else { x };
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'V' | b'v' => {
                while let Some((y, n)) = read1(b, i) {
                    i = n;
                    cy = if rel { cy + y } else { y };
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'C' | b'c' => {
                while let Some((nums, n)) = read_n(b, i, 6) {
                    i = n;
                    let (x1, y1, x2, y2, x, y) =
                        (nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]);
                    let (c1x, c1y, c2x, c2y, ex, ey) = if rel {
                        (cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y)
                    } else {
                        (x1, y1, x2, y2, x, y)
                    };
                    path.cubic_bezier_to(at(ex, ey), at(c1x, c1y), at(c2x, c2y));
                    cx = ex;
                    cy = ey;
                    lx = c2x;
                    ly = c2y;
                }
                prev = cmd;
            }
            b'S' | b's' => {
                while let Some((nums, n)) = read_n(b, i, 4) {
                    i = n;
                    let (x2, y2, x, y) = (nums[0], nums[1], nums[2], nums[3]);
                    let (c1x, c1y) = if cubic {
                        (2. * cx - lx, 2. * cy - ly)
                    } else {
                        (cx, cy)
                    };
                    let (c2x, c2y, ex, ey) = if rel {
                        (cx + x2, cy + y2, cx + x, cy + y)
                    } else {
                        (x2, y2, x, y)
                    };
                    path.cubic_bezier_to(at(ex, ey), at(c1x, c1y), at(c2x, c2y));
                    cx = ex;
                    cy = ey;
                    lx = c2x;
                    ly = c2y;
                }
                prev = cmd;
            }
            b'A' | b'a' => {
                while let Some((nums, n)) = read_arc(b, i) {
                    i = n;
                    let (rx, ry, phi, large, sweep, x, y) = (
                        nums[0],
                        nums[1],
                        nums[2],
                        nums[3] >= 0.5,
                        nums[4] >= 0.5,
                        nums[5],
                        nums[6],
                    );
                    let (ex, ey) = if rel { (cx + x, cy + y) } else { (x, y) };
                    arc_to(path, at, cx, cy, rx, ry, phi, large, sweep, ex, ey);
                    cx = ex;
                    cy = ey;
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx;
                cy = sy;
                lx = cx;
                ly = cy;
                prev = cmd;
            }
            _ => break,
        }
        if i == before {
            break;
        }
    }
}

fn arc_to(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    x1: f32,
    y1: f32,
    mut rx: f32,
    mut ry: f32,
    phi_deg: f32,
    large: bool,
    sweep: bool,
    x2: f32,
    y2: f32,
) {
    if (x1 - x2).abs() < 1e-5 && (y1 - y2).abs() < 1e-5 {
        return;
    }
    rx = rx.abs();
    ry = ry.abs();
    if rx < 1e-5 || ry < 1e-5 {
        path.line_to(at(x2, y2));
        return;
    }
    let phi = phi_deg.to_radians();
    let (sp, cp) = (phi.sin(), phi.cos());
    let (dx, dy) = ((x1 - x2) / 2., (y1 - y2) / 2.);
    let x1p = cp * dx + sp * dy;
    let y1p = -sp * dx + cp * dy;
    let lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lam > 1. {
        let s = lam.sqrt();
        rx *= s;
        ry *= s;
    }
    let (rx2, ry2) = (rx * rx, ry * ry);
    let num = (rx2 * ry2 - rx2 * y1p * y1p - ry2 * x1p * x1p).max(0.);
    let den = (rx2 * y1p * y1p + ry2 * x1p * x1p).max(1e-12);
    let coef = (if large == sweep { -1. } else { 1. }) * (num / den).sqrt();
    let cxp = coef * rx * y1p / ry;
    let cyp = coef * -ry * x1p / rx;
    let cx = cp * cxp - sp * cyp + (x1 + x2) / 2.;
    let cy = sp * cxp + cp * cyp + (y1 + y2) / 2.;
    let theta1 = ang(1., 0., (x1p - cxp) / rx, (y1p - cyp) / ry);
    let mut dtheta = ang(
        (x1p - cxp) / rx,
        (y1p - cyp) / ry,
        (-x1p - cxp) / rx,
        (-y1p - cyp) / ry,
    );
    if !sweep && dtheta > 0. {
        dtheta -= std::f32::consts::TAU;
    }
    if sweep && dtheta < 0. {
        dtheta += std::f32::consts::TAU;
    }
    if dtheta.abs() < 1e-4 {
        path.line_to(at(x2, y2));
        return;
    }
    let segs = (dtheta.abs() / (std::f32::consts::FRAC_PI_2))
        .ceil()
        .clamp(1., 8.) as i32;
    let dt = dtheta / segs as f32;
    let mut t0 = theta1;
    for _ in 0..segs {
        let t1 = t0 + dt;
        let k = (4. / 3.) * (dt / 4.).tan();
        let (c0, s0) = (t0.cos(), t0.sin());
        let (c1, s1) = (t1.cos(), t1.sin());
        let map = |x: f32, y: f32| {
            let (x, y) = (x * rx, y * ry);
            at(cx + cp * x - sp * y, cy + sp * x + cp * y)
        };
        path.cubic_bezier_to(
            map(c1, s1),
            map(c0 - k * s0, s0 + k * c0),
            map(c1 + k * s1, s1 - k * c1),
        );
        t0 = t1;
    }
    path.line_to(at(x2, y2));
}

fn ang(ux: f32, uy: f32, vx: f32, vy: f32) -> f32 {
    let ul = (ux * ux + uy * uy).sqrt();
    let vl = (vx * vx + vy * vy).sqrt();
    if ul < 1e-6 || vl < 1e-6 {
        return 0.;
    }
    let dot = ((ux * vx + uy * vy) / (ul * vl)).clamp(-1., 1.);
    let mut a = dot.acos();
    if ux * vy - uy * vx < 0. {
        a = -a;
    }
    a
}

fn skip(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b',') {
        i += 1;
    }
    i
}

fn read1(b: &[u8], i: usize) -> Option<(f32, usize)> {
    let i = skip(b, i);
    if i >= b.len() || b[i].is_ascii_alphabetic() {
        return None;
    }
    read_num(b, i)
}

fn read2(b: &[u8], i: usize) -> Option<(f32, f32, usize)> {
    let (x, i) = read1(b, i)?;
    let (y, i) = read1(b, i)?;
    Some((x, y, i))
}

fn read_n(b: &[u8], i: usize, n: usize) -> Option<(Vec<f32>, usize)> {
    let mut i = i;
    let mut nums = Vec::with_capacity(n);
    for _ in 0..n {
        let (v, n) = read1(b, i)?;
        nums.push(v);
        i = n;
    }
    Some((nums, i))
}

fn read_arc(b: &[u8], i: usize) -> Option<(Vec<f32>, usize)> {
    read_n(b, i, 7)
}

fn read_num(b: &[u8], i: usize) -> Option<(f32, usize)> {
    let i = skip(b, i);
    if i >= b.len() {
        return None;
    }
    let start = i;
    let mut i = i;
    if b[i] == b'+' || b[i] == b'-' {
        i += 1;
    }
    if i >= b.len() {
        return None;
    }
    let mut saw_digit = false;
    let mut saw_dot = false;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_digit() {
            saw_digit = true;
            i += 1;
        } else if c == b'.' && !saw_dot {
            saw_dot = true;
            i += 1;
        } else {
            break;
        }
    }
    if !saw_digit {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let exp = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp {
            i = j;
        }
    }
    let text = std::str::from_utf8(&b[start..i]).ok()?;
    Some((svg_num(text)?, i))
}

fn svg_num(text: &str) -> Option<f32> {
    if let Ok(v) = text.parse::<f32>() {
        return Some(v);
    }
    let fixed = if let Some(rest) = text.strip_prefix("-.") {
        format!("-0.{rest}")
    } else if let Some(rest) = text.strip_prefix("+.") {
        format!("0.{rest}")
    } else if let Some(rest) = text.strip_prefix('.') {
        format!("0.{rest}")
    } else {
        return None;
    };
    fixed.parse().ok()
}

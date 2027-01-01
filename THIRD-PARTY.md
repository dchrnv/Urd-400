# Чужое в Urd 400

Сам движок, шейдеры и числа плёнок написаны для этого проекта. Ниже то, чем он пользуется.

## Методы

- Снимок из зёрен: A. Newson, J. Delon, B. Galerne, «A Stochastic Film Grain Model for Resolution-Independent Rendering», Computer Graphics Forum, 2017. Взята идея из статьи, код авторов не использован.
- Край человека по соседним точкам: A. Levin, D. Lischinski, Y. Weiss, «A Closed-Form Solution to Natural Image Matting», CVPR, 2006. Реализация своя.
- Уточнение края силуэта: K. He, J. Sun, X. Tang, «Guided Image Filtering», ECCV, 2010. Реализация своя.
- Небо на снимке: Y. Shen, Q. Wang, «Sky Region Detection in a Single Image for Autonomous Ground Robot Navigation», Int. J. of Advanced Robotic Systems, 2013. Взята мысль, реализация своя.
- Убрать лишнее: C. Barnes и др., «PatchMatch», SIGGRAPH, 2009; Y. Wexler, E. Shechtman, M. Irani, «Space-Time Completion of Video», IEEE TPAMI, 2007; A. Newson и др., «Video Inpainting of Complex Scenes», SIAM J. Imaging Sciences, 2014. Взяты мысли, реализация своя.
- Прямые линии для автогоризонта: R. Grompone von Gioi, J. Jakubowicz, J.-M. Morel, G. Randall, «LSD: A Fast Line Segment Detector with a False Detection Control», IEEE TPAMI, 2010. Взята мысль, реализация своя и проще.

## Главные библиотеки

| Библиотека | Для чего | Лицензия |
| --- | --- | --- |
| [bytemuck](https://github.com/Lokathor/bytemuck) 1.25.2 | передача чисел видеокарте | Zlib OR Apache-2.0 OR MIT |
| [eframe](https://github.com/emilk/egui/tree/main/crates/eframe) 0.38.1 | окно | MIT OR Apache-2.0 |
| [egui](https://github.com/emilk/egui) 0.38.1 | окно | MIT OR Apache-2.0 |
| [image](https://github.com/image-rs/image) 0.25.10 | чтение и запись JPEG, PNG, WebP, TIFF | MIT OR Apache-2.0 |
| [pollster](https://github.com/zesterer/pollster) 0.4.0 | ожидание видеокарты | Apache-2.0/MIT |
| [pollster](https://github.com/zesterer/pollster) 1.0.3 | ожидание видеокарты | MIT OR Apache-2.0 |
| [rfd](https://github.com/PolyMeilex/rfd) 0.18.0 | окно выбора файла | MIT |
| [skrifa](https://github.com/googlefonts/fontations) 0.49.0 | буквы подписей | MIT OR Apache-2.0 |
| [wgpu](https://github.com/gfx-rs/wgpu) 30.0.2 | работа с видеокартой | MIT OR Apache-2.0 |
| [winit](https://github.com/rust-windowing/winit) 0.30.13 | окно | Apache-2.0 |

## Шрифты

- Onest, лицензия [OFL-1.1](crates/urd/fonts/LICENSE-Onest.txt)
- Jost, лицензия [OFL-1.1](crates/urd/fonts/LICENSE-Jost.txt)
- Cormorant Garamond, лицензия [OFL-1.1](crates/urd/fonts/LICENSE-CormorantGaramond.txt)
- Caveat, лицензия [OFL-1.1](crates/urd/fonts/LICENSE-Caveat.txt), собран из частей: латиница и кириллица в одном файле
- Shantell Sans, лицензия [OFL-1.1](crates/urd/fonts/LICENSE-ShantellSans.txt), жирное начертание, только латиница и кириллица
- Marck Script, лицензия [OFL-1.1](crates/urd/fonts/LICENSE-MarckScript.txt), без изменений
- Bad Script, лицензия [OFL-1.1](crates/urd/fonts/LICENSE-BadScript.txt), только латиница и кириллица
- Amatic SC, лицензия [OFL-1.1](crates/urd/fonts/LICENSE-AmaticSC.txt), только латиница и кириллица
- Fira Mono, лицензия [OFL-1.1](crates/urd/fonts/LICENSE-FiraMono.txt), собран так же

## Все библиотеки

Вместе с теми, что подтянулись за главными: 199.

| Библиотека | Лицензия |
| --- | --- |
| accesskit 0.25.2 | MIT OR Apache-2.0 |
| adler2 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| adler32furious 0.1.2 | MIT OR Apache-2.0 |
| ahash 0.8.17 | MIT OR Apache-2.0 |
| allocator-api2 0.2.22 | MIT OR Apache-2.0 |
| arboard 3.7.0 | MIT OR Apache-2.0 |
| arrayvec 0.7.9 | MIT OR Apache-2.0 |
| as-raw-xcb-connection 1.0.1 | MIT OR Apache-2.0 |
| ash 0.38.0+1.3.281 | MIT OR Apache-2.0 |
| autocfg 1.5.2 | Apache-2.0 OR MIT |
| bit-set 0.10.0 | Apache-2.0 OR MIT |
| bit-vec 0.9.1 | Apache-2.0 OR MIT |
| bitflags 2.13.3 | MIT OR Apache-2.0 |
| bytemuck 1.25.2 | Zlib OR Apache-2.0 OR MIT |
| bytemuck_derive 1.12.1 | Zlib OR Apache-2.0 OR MIT |
| byteorder-lite 0.1.0 | Unlicense OR MIT |
| calloop 0.13.0 | MIT |
| calloop-wayland-source 0.3.0 | MIT |
| cc 1.16.0 | MIT OR Apache-2.0 |
| cfg-if 1.0.5 | MIT OR Apache-2.0 |
| cfg_aliases 0.2.2 | MIT |
| codespan-reporting 0.13.1 | Apache-2.0 |
| color 0.3.3 | Apache-2.0 OR MIT |
| crc32fast 1.5.6 | MIT OR Apache-2.0 |
| cursor-icon 1.2.0 | MIT OR Apache-2.0 OR Zlib |
| dlib 0.5.3 | MIT |
| document-features 0.2.12 | MIT OR Apache-2.0 |
| downcast-rs 1.2.1 | MIT/Apache-2.0 |
| dpi 0.1.2 | Apache-2.0 AND MIT |
| ecolor 0.38.1 | MIT OR Apache-2.0 |
| eframe 0.38.1 | MIT OR Apache-2.0 |
| egui 0.38.1 | MIT OR Apache-2.0 |
| egui-wgpu 0.38.1 | MIT OR Apache-2.0 |
| egui-winit 0.38.1 | MIT OR Apache-2.0 |
| egui_glow 0.38.1 | MIT OR Apache-2.0 |
| either 1.19.0 | MIT OR Apache-2.0 |
| emath 0.38.1 | MIT OR Apache-2.0 |
| epaint 0.38.1 | MIT OR Apache-2.0 |
| epaint_default_fonts 0.38.1 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 |
| equivalent 1.0.3 | Apache-2.0 OR MIT |
| errno 0.3.15 | MIT OR Apache-2.0 |
| euclid 0.22.14 | MIT OR Apache-2.0 |
| fax 0.2.7 | MIT |
| fdeflate 0.3.7 | MIT OR Apache-2.0 |
| fearless_simd 1.4.0 | Apache-2.0 OR MIT |
| fearless_simd_macros 0.1.0 | Apache-2.0 OR MIT |
| find-msvc-tools 0.1.18 | MIT OR Apache-2.0 |
| fixedbitset 0.5.9 | MIT OR Apache-2.0 |
| flate2 1.2.0 | MIT OR Apache-2.0 |
| foldhash 0.1.5 | Zlib |
| foldhash 0.2.0 | Zlib |
| font-types 0.12.7 | MIT OR Apache-2.0 |
| gethostname 1.1.0 | Apache-2.0 |
| getrandom 0.4.4 | MIT OR Apache-2.0 |
| gl_generator 0.14.0 | Apache-2.0 |
| glifo 0.5.0 | Apache-2.0 OR MIT |
| glow 0.17.0 | MIT OR Apache-2.0 OR Zlib |
| glutin 0.32.3 | Apache-2.0 |
| glutin-winit 0.5.0 | MIT |
| glutin_egl_sys 0.7.1 | Apache-2.0 |
| glutin_glx_sys 0.6.1 | Apache-2.0 |
| gpu-allocator 0.28.0 | MIT OR Apache-2.0 |
| guillotiere 0.7.0 | MIT/Apache-2.0 |
| half 2.7.1 | MIT OR Apache-2.0 |
| harfrust 0.15.0 | MIT |
| hashbrown 0.15.5 | MIT OR Apache-2.0 |
| hashbrown 0.16.1 | MIT OR Apache-2.0 |
| hashbrown 0.17.2 | MIT OR Apache-2.0 |
| image 0.25.10 | MIT OR Apache-2.0 |
| image-webp 0.2.5 | MIT OR Apache-2.0 |
| indexmap 2.15.0 | Apache-2.0 OR MIT |
| itertools 0.15.0 | MIT OR Apache-2.0 |
| jobserver 0.1.36 | MIT OR Apache-2.0 |
| khronos-egl 6.0.0 | MIT/Apache-2.0 |
| khronos_api 3.1.0 | Apache-2.0 |
| kurbo 0.13.2 | Apache-2.0 OR MIT |
| libc 0.2.192 | MIT OR Apache-2.0 |
| libloading 0.8.9 | ISC |
| libm 0.2.16 | MIT |
| linebender_resource_handle 0.1.1 | Apache-2.0 OR MIT |
| linux-raw-sys 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| linux-raw-sys 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| litrs 1.1.0 | MIT OR Apache-2.0 |
| lock_api 0.4.14 | MIT OR Apache-2.0 |
| log 0.4.35 | MIT OR Apache-2.0 |
| memchr 2.8.4 | Unlicense OR MIT |
| memmap2 0.9.12 | MIT OR Apache-2.0 |
| miniz_oxide 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| miniz_oxide 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| moxcms 0.8.2 | BSD-3-Clause OR Apache-2.0 |
| naga 30.0.2 | MIT OR Apache-2.0 |
| naga-types 30.0.2 | MIT OR Apache-2.0 |
| nohash-hasher 0.2.0 | Apache-2.0 OR MIT |
| nom 8.0.0 | MIT |
| num-traits 0.2.19 | MIT OR Apache-2.0 |
| once_cell 1.21.4 | MIT OR Apache-2.0 |
| ordered-float 5.5.1 | MIT |
| os_pipe 1.2.4 | MIT |
| parking_lot 0.12.5 | MIT OR Apache-2.0 |
| parking_lot_core 0.9.12 | MIT OR Apache-2.0 |
| peniko 0.6.1 | Apache-2.0 OR MIT |
| percent-encoding 2.3.2 | MIT OR Apache-2.0 |
| petgraph 0.8.3 | MIT OR Apache-2.0 |
| pin-project-lite 0.2.19 | Apache-2.0 OR MIT |
| pkg-config 0.3.34 | MIT OR Apache-2.0 |
| png 0.18.1 | MIT OR Apache-2.0 |
| polling 3.12.0 | Apache-2.0 OR MIT |
| pollster 0.4.0 | Apache-2.0/MIT |
| pollster 1.0.3 | MIT OR Apache-2.0 |
| polycool 0.4.0 | MIT OR Apache-2.0 |
| presser 0.3.1 | MIT OR Apache-2.0 |
| proc-macro2 1.0.113 | MIT OR Apache-2.0 |
| profiling 1.0.18 | MIT OR Apache-2.0 |
| pxfm 0.2.5 | BSD-3-Clause OR Apache-2.0 |
| quick-error 2.0.1 | MIT/Apache-2.0 |
| quick-xml 0.41.0 | MIT |
| quote 1.0.47 | MIT OR Apache-2.0 |
| raw-window-handle 0.6.2 | MIT OR Apache-2.0 OR Zlib |
| read-fonts 0.46.0 | MIT OR Apache-2.0 |
| renderdoc-sys 1.1.0 | MIT OR Apache-2.0 |
| rfd 0.18.0 | MIT |
| rustc-hash 1.1.0 | Apache-2.0/MIT |
| rustc-hash 2.1.5 | Apache-2.0 OR MIT |
| rustix 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| rustix 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| scoped-tls 1.0.1 | MIT/Apache-2.0 |
| scopeguard 1.2.0 | MIT OR Apache-2.0 |
| self_cell 1.3.0 | Apache-2.0 OR GPL-2.0-only |
| serde 1.0.230 | MIT OR Apache-2.0 |
| serde_core 1.0.230 | MIT OR Apache-2.0 |
| serde_derive 1.0.230 | MIT OR Apache-2.0 |
| shlex 2.0.1 | MIT OR Apache-2.0 |
| simd-adler32 0.3.10 | MIT |
| sirocco 0.4.3 | MIT OR Apache-2.0 |
| skrifa 0.49.0 | MIT OR Apache-2.0 |
| slab 0.4.12 | MIT |
| smallvec 1.16.7 | MIT OR Apache-2.0 |
| smithay-client-toolkit 0.19.2 | MIT |
| smol_str 0.2.2 | MIT OR Apache-2.0 |
| spirv 0.4.0+sdk-1.4.341.0 | Apache-2.0 |
| stable_deref_trait 1.2.1 | MIT OR Apache-2.0 |
| static_assertions 1.1.0 | MIT OR Apache-2.0 |
| syn 2.0.119 | MIT OR Apache-2.0 |
| syn 3.0.12 | MIT OR Apache-2.0 |
| synstructure 0.14.0 | MIT |
| termcolor 1.4.1 | Unlicense OR MIT |
| thiserror 1.0.69 | MIT OR Apache-2.0 |
| thiserror 2.0.27 | MIT OR Apache-2.0 |
| thiserror-impl 1.0.69 | MIT OR Apache-2.0 |
| thiserror-impl 2.0.27 | MIT OR Apache-2.0 |
| tiff 0.11.3 | MIT |
| tracing 0.1.45 | MIT |
| tracing-core 0.1.37 | MIT |
| tree_magic_mini 3.2.2 | MIT |
| type-map 0.5.1 | MIT/Apache-2.0 |
| unicode-general-category 1.1.0 | Apache-2.0 |
| unicode-ident 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-properties 0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-segmentation 1.14.0 | MIT OR Apache-2.0 |
| unicode-width 0.2.3 | MIT OR Apache-2.0 |
| uuid 1.30.0 | Apache-2.0 OR MIT |
| vello_common 0.4.0 | Apache-2.0 OR MIT |
| vello_cpu 0.4.0 | Apache-2.0 OR MIT |
| version_check 0.9.5 | MIT/Apache-2.0 |
| wayland-backend 0.3.17 | MIT |
| wayland-client 0.31.15 | MIT |
| wayland-csd-frame 0.3.0 | MIT |
| wayland-cursor 0.31.14 | MIT |
| wayland-protocols 0.32.13 | MIT |
| wayland-protocols-plasma 0.3.12 | MIT |
| wayland-protocols-wlr 0.3.12 | MIT |
| wayland-scanner 0.31.11 | MIT |
| wayland-sys 0.31.11 | MIT |
| web-time 1.1.0 | MIT OR Apache-2.0 |
| weezl 0.1.12 | MIT OR Apache-2.0 |
| wgpu 30.0.2 | MIT OR Apache-2.0 |
| wgpu-core 30.0.2 | MIT OR Apache-2.0 |
| wgpu-core-deps-windows-linux-android 30.0.2 | MIT OR Apache-2.0 |
| wgpu-hal 30.0.2 | MIT OR Apache-2.0 |
| wgpu-naga-bridge 30.0.2 | MIT OR Apache-2.0 |
| wgpu-types 30.0.2 | MIT OR Apache-2.0 |
| winit 0.30.13 | Apache-2.0 |
| wl-clipboard-rs 0.9.5 | MIT OR Apache-2.0 |
| x11-dl 2.21.0 | MIT |
| x11rb 0.13.2 | MIT OR Apache-2.0 |
| x11rb-protocol 0.13.2 | MIT OR Apache-2.0 |
| xcursor 0.3.12 | MIT |
| xkbcommon-dl 0.4.2 | MIT |
| xkeysym 0.2.1 | MIT OR Apache-2.0 OR Zlib |
| xml-rs 0.8.29 | MIT |
| yoke 0.8.4 | Unicode-3.0 |
| yoke-derive 0.8.4 | Unicode-3.0 |
| zerocopy 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zerocopy-derive 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zerofrom 0.1.8 | Unicode-3.0 |
| zerofrom-derive 0.1.8 | Unicode-3.0 |
| zlib-rs 0.6.10 | Zlib |
| zune-core 0.5.6 | MIT OR Apache-2.0 OR Zlib |
| zune-jpeg 0.5.19 | MIT OR Apache-2.0 OR Zlib |

## Названия

Названия плёнок и фирм принадлежат их владельцам. Проект с ними не связан, плёнки здесь имитации.

## Модель глубины

- MiDaS v2.1 small, Intel ISL, лицензия [MIT](crates/urd-core/data/LICENSE-MiDaS.txt), https://github.com/isl-org/MiDaS. Веса в `crates/urd-core/data/depth.bin`, приведены к одному байту на число; выполняющий их код свой.
- MODNet, Zhanghan Ke и др., лицензия [Apache 2.0](crates/urd-core/data/LICENSE-MODNet.txt), https://github.com/ZHKKKe/MODNet. Граница человека. Веса в `crates/urd-core/data/matte.bin`, изменены: приведены к одному байту на число, часть слоёв сложена.
- Real-ESRGAN (realesr-general-x4v3), Xintao Wang и др., лицензия [BSD-3-Clause](crates/urd-core/data/LICENSE-Real-ESRGAN.txt), https://github.com/xinntao/Real-ESRGAN. Линии при увеличении. Веса в `crates/urd-core/data/raise.bin`, приведены к половинной точности и переставлены; выполняющий их код свой.
- MediaPipe Selfie Segmentation, Google, лицензия [Apache 2.0](crates/urd-core/data/LICENSE-MediaPipe.txt), https://github.com/google-ai-edge/mediapipe. Есть ли на снимке человек. Веса в `crates/urd-core/data/person.bin`, изменены: приведены к одному байту на число.

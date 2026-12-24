# Third-party notices

SubtitleIN ships the open-source and third-party pieces below. Each keeps its own license. The installer carries the full license texts in the `licenses` folder of the install directory. `scripts/notices.py` regenerates this file and that folder.

## Speech models

Downloaded on first launch from Hugging Face, at pinned versions (`sidecar/models.json`). They are not in this repository.

| Model | Author | License |
|---|---|---|
| faster-whisper-large-v3 (CTranslate2 conversion of Whisper large-v3) | Systran; original model by OpenAI | MIT (conversion); Apache-2.0 (original weights) |
| wav2vec2-base-960h | Facebook AI (Meta) | Apache-2.0 |

## Fonts

| Font | Author | License |
|---|---|---|
| Inter | The Inter Project Authors (Rasmus Andersson) | SIL Open Font License 1.1 |
| JetBrains Mono | The JetBrains Mono Project Authors | SIL Open Font License 1.1 |

Captions use the fonts already installed on your PC; none are bundled for them.

## FFmpeg and its libraries

`ffmpeg.exe`, `ffprobe.exe` and libass with the libraries they load come from the MSYS2 UCRT64 packages listed here. FFmpeg is built with `--enable-gpl --enable-version3`, so FFmpeg as shipped is under the GNU GPL version 3 or later. It runs as a separate program. The source code for each package at the listed version is published by MSYS2 at https://github.com/msys2/MINGW-packages and https://repo.msys2.org/mingw/sources/.

| Package | Version | Home page | License |
|---|---|---|---|
| aom | 3.15.3-1 | https://aomedia.org/ | BSD-2-Clause |
| brotli | 1.2.1-2 | https://github.com/google/brotli | MIT |
| bzip2 | 1.0.8-4 | https://sourceware.org/bzip2/ | custom |
| cairo | 1.18.6-2 | https://cairographics.org/ | LGPL-2.1-or-later OR MPL-1.1 |
| dav1d | 1.5.5-1 | https://code.videolan.org/videolan/dav1d | BSD-2-Clause |
| expat | 2.11.0-1 | https://libexpat.github.io/ | MIT |
| ffmpeg | 9.1-3 | https://ffmpeg.org/ | GPL-3.0-or-later |
| fontconfig | 2.18.4-1 | https://wiki.freedesktop.org/www/Software/fontcon… | custom |
| freetype | 2.15.0-1 | https://www.freetype.org/ | GPL-2.0-or-later OR FTL |
| fribidi | 1.0.18-1 | https://github.com/fribidi/fribidi | LGPL-2.1-or-later |
| gdk-pixbuf2 | 2.44.8-1 | https://gitlab.gnome.org/GNOME/gdk-pixbuf | LGPL-2.1-or-later |
| gettext-runtime | 1.0-1 | https://www.gnu.org/software/gettext/ | GPL-3.0-or-later AND LGPL-2.1-or-later |
| ggml | 1.3.0-1 | https://github.com/ggml-org/ggml | MIT |
| glib2 | 2.90.3-1 | https://gitlab.gnome.org/GNOME/glib | LGPL-2.1-or-later |
| gmp | 6.3.0-3 | https://gmplib.org/ | LGPL-3.0-or-later AND GPL-2.0-or-later |
| gnutls | 3.8.14-1 | https://www.gnutls.org/ | GPL-3.0-or-later  LGPL-2.1-or-later |
| graphite2 | 1.3.15-1 | https://github.com/silnrsi/graphite | LGPL-2.1-or-later |
| gsm | 1.0.24-1 | https://www.quut.com/gsm/ | custom |
| harfbuzz | 15.2.0-2 | https://harfbuzz.github.io/ | MIT |
| highway | 1.4.0-3 | https://github.com/google/highway | Apache-2.0 |
| jbigkit | 2.2-1 | https://www.cl.cam.ac.uk/~mgk25/jbigkit/ | GPL-2.0 |
| lame | 4.1-1 | https://lame.sourceforge.io/ | LGPL |
| lcms2 | 2.20-1 | https://www.littlecms.com/color-engine/ | MIT AND GPL-3.0-or-later |
| lerc | 4.3.1-1 | https://github.com/Esri/lerc | Apache-2.0 |
| libass | 0.17.5-1 | https://github.com/libass/libass | ISC |
| libbluray | 1.5.0-1 | https://www.videolan.org/developers/libbluray.html | LGPL-2.1-or-later |
| libcaca | 0.99.beta20-8 | https://github.com/cacalabs/libcaca | LGPL |
| libdatrie | 0.2.14-1 | https://linux.thai.net/projects/datrie | LGPL |
| libdeflate | 1.27-1 | https://github.com/ebiggers/libdeflate | MIT |
| libdovi | 3.4.0-1 | https://github.com/quietvoid/dovi_tool/tree/main/… | MIT |
| libffi | 3.8.3-1 | https://sourceware.org/libffi | MIT |
| libgcc | 16.2.0-7 | https://gcc.gnu.org | GPL-3.0-or-later WITH GCC-exception-3.1 AND GFDL-1.3-or-later |
| libgme | 0.6.6-1 | https://github.com/libgme/game-music-emu | LGPL-2.1-or-later |
| libgomp | 16.2.0-7 | https://gcc.gnu.org | GPL-3.0-or-later WITH GCC-exception-3.1 AND GFDL-1.3-or-later |
| libiconv | 1.19.1-1 | https://www.gnu.org/software/libiconv/ | LGPL-2.1-or-later  documentation:GPL-3.0-or-later |
| libidn2 | 2.3.8-5 | https://www.gnu.org/software/libidn/#libidn2 | GPL-2.0-or-later  LGPL-3.0-or-later |
| libjpeg-turbo | 3.2.2-1 | https://libjpeg-turbo.virtualgl.org/ | custom:BSD-like |
| libjxl | 0.13.0-1 | https://jpeg.org/jpegxl/ | BSD-3-Clause |
| liblc3 | 1.1.3-1 | https://github.com/google/liblc3 | Apache-2.0 |
| libmodplug | 0.8.9.2-1 | https://modplug-xmms.sourceforge.io/ | PublicDomain |
| libogg | 1.3.6-1 | https://xiph.org/ | BSD-3-Clause |
| libplacebo | 7.387.0-1 | https://code.videolan.org/videolan/libplacebo | LGPL2.1 |
| libpng | 1.6.59-2 | http://www.libpng.org/pub/png/libpng.html | custom |
| librsvg | 2.63.5-1 | https://wiki.gnome.org/Projects/LibRsvg | LGPL-2.1-or-later |
| libsoxr | 0.1.3-6 | https://sourceforge.net/p/soxr/wiki/Home/ | LGPL-2.1-or-later |
| libssh | 0.12.2-2 | https://www.libssh.org/ | LGPL-2.1-or-later |
| libstdc++ | 16.2.0-7 | https://gcc.gnu.org | GPL-3.0-or-later WITH GCC-exception-3.1 AND GFDL-1.3-or-later |
| libtasn1 | 4.21.0-2 | https://www.gnu.org/software/libtasn1/ | GPL-3.0-or-later AND LGPL-2.1-or-later |
| libthai | 0.1.30-1 | https://linux.thai.net/projects/libthai | LGPL-2.1-or-later |
| libtheora | 1.2.0-2 | https://www.theora.org | BSD-3-Clause |
| libtiff | 4.7.2-2 | https://libtiff.gitlab.io/libtiff/ | MIT |
| libunibreak | 7.0-1 | https://github.com/adah1972/libunibreak/ | Zlib |
| libunistring | 1.5-1 | https://www.gnu.org/software/libunistring | LGPL-3.0-or-later OR GPL-3.0-or-later |
| libva | 2.24.1-1 | https://intel.github.io/libva/ | MIT |
| libvorbis | 1.3.7-3 | https://xiph.org/ | custom |
| libvpl | 2.17.0-1 | https://intel.github.io/libvpl | MIT |
| libvpx | 1.17.0-1 | https://www.webmproject.org/ | BSD-3-Clause |
| libwebp | 1.6.0-1 | https://developers.google.com/speed/webp/ | BSD-3-Clause |
| libwinpthread | 14.0.0.r777.g38da246f8-2 | https://www.mingw-w64.org/ | MIT AND BSD-3-Clause |
| libx264 | 0.165.r3222.b35605a-3 | https://www.videolan.org/developers/x264.html | custom |
| libxml2 | 2.15.4-3 | https://gitlab.gnome.org/GNOME/libxml2/-/wikis/ho… | MIT |
| mpg123 | 1.34.1-1 | https://www.mpg123.com/ | LGPL-2.1-or-later |
| nettle | 4.0-1 | https://www.lysator.liu.se/~nisse/nettle | GPL-2.0-or-later  LGPL-3.0-or-later |
| openal | 1.25.2-1 | https://github.com/kcat/openal-soft | GPL-2.0-or-later |
| opencore-amr | 0.1.6-1 | https://opencore-amr.sourceforge.io/ | Apache |
| openjpeg2 | 2.5.4-2 | https://www.openjpeg.org/ | BSD-2-Clause |
| openssl | 4.1.1-2 | https://openssl-library.org | Apache-2.0 |
| opus | 1.6.1-2 | https://www.opus-codec.org/ | BSD-3-Clause |
| p11-kit | 0.26.6-1 | https://p11-glue.freedesktop.org/p11-kit.html | BSD-3-Clause |
| pango | 1.59.0-1 | https://www.pango.org/ | LGPL-2.1 |
| pcre2 | 10.50-2 | https://pcre.org/ | BSD-3-Clause |
| pixman | 0.46.4-3 | https://gitlab.freedesktop.org/pixman/pixman | MIT |
| rav1e | 0.8.1-1 | https://github.com/xiph/rav1e/ | BSD-2-Clause |
| rtmpdump | 2.6-2 | https://rtmpdump.mplayerhq.hu/ | GPL-2.0-or-later  LGPL-2.1-or-later |
| shaderc | 2026.5-1 | https://github.com/google/shaderc | Apache-2.0 |
| speex | 1.2.1-1 | https://speex.org/ | BSD |
| spirv-cross | 1~1.4.370.0-1 | https://github.com/KhronosGroup/SPIRV-Cross/ | Apache-2.0 |
| srt | 1.5.7-2 | https://www.srtalliance.org/ | MPL-2.0 |
| svt-av1 | 4.3.1-1 | https://github.com/AOMediaCodec/SVT-AV1 | BSD-3-Clause-Clear |
| vid.stab | 1.1.2-1 | http://public.hronopik.de/vid.stab | GPL-2.0-or-later |
| vulkan-loader | 1~1.4.370.0-1 | https://www.khronos.org/vulkan/ | Apache-2.0 |
| whisper.cpp | 1~1.9.6.r305.gc331e9ca3-1 | https://github.com/ggml-org/whisper.cpp | MIT |
| x265 | 4.4-1 | https://www.x265.org | GPL |
| xvidcore | 1.3.7-5 | https://www.xvid.com/ | GPL |
| xz | 5.8.5-1 | https://tukaani.org/xz | 0BSD AND LGPL-2.1-or-later AND GPL-2.0-or-later |
| zimg | 3.0.6-3 | https://github.com/sekrit-twc/zimg | WTFPL |
| zlib | 1.4-3 | https://www.zlib.net/ | Zlib |
| zstd | 1.6.0-1 | https://facebook.github.io/zstd/ | BSD-3-Clause OR GPL-2.0-or-later |
| zvbi | 0.2.46-1 | http://zapping.sourceforge.net/cgi-bin/view/ZVBI/… | GPL-2.0-or-later AND BSD-2-Clause AND LGPL-2.1-or-later AND MIT |

## Python runtime and packages

The speech step runs in a private copy of Python inside the install folder.

| Package | Version | Author | License |
|---|---|---|---|
| Python | 3.10 | Python Software Foundation | PSF-2.0 |
| annotated-doc | 0.0.6 | Sebastián Ramírez | MIT |
| annotated-types | 0.8.0 | Adrian Garcia Badaracco | MIT |
| anyio | 4.16.0 | Alex Grönholm | MIT |
| click | 8.5.1 | see PyPI | BSD-3-Clause |
| colorama | 0.4.6 | Jonathan Hartley | BSD License |
| coloredlogs | 15.0.1 | Peter Odding | MIT |
| ctranslate2 | 4.9.4 | OpenNMT | MIT |
| exceptiongroup | 1.3.2 | Alex Grönholm | MIT License |
| faster-whisper | 1.2.1 | Guillaume Klein | MIT |
| filelock | 4.1.0 | see PyPI | MIT |
| flatbuffers | 26.12.11 | Derek Bailey | Apache 2.0 |
| fsspec | 2026.9.0 | see PyPI | BSD-3-Clause |
| h11 | 0.16.0 | Nathaniel J. Smith | MIT |
| hf-xet | 1.8.2 | see PyPI | Apache-2.0 |
| httpcore2 | 2.14.0 | Tom Christie | BSD-3-Clause |
| httpx2 | 2.14.0 | Tom Christie | BSD-3-Clause |
| huggingface_hub | 2.8.0 | Hugging Face, Inc. | Apache-2.0 |
| humanfriendly | 10.1 | Peter Odding | MIT |
| idna | 3.22 | Kim Davies | BSD-3-Clause |
| iniconfig | 2.3.1 | Ronny Pfannschmidt | MIT |
| Jinja2 | 3.1.6 | see PyPI | BSD License |
| markdown-it-py | 4.4.0 | Chris Sewell | MIT License |
| MarkupSafe | 3.0.4 | see PyPI | BSD-3-Clause |
| mdurl | 0.1.2 | Taneli Hukkinen | MIT License |
| mpmath | 1.3.0 | Fredrik Johansson | BSD |
| networkx | 3.4.2 | Aric Hagberg | BSD License |
| numpy | 2.2.6 | Travis E. Oliphant et al. | BSD License |
| onnxruntime | 1.23.2 | Microsoft Corporation | MIT License |
| packaging | 26.4 | Donald Stufft | Apache-2.0 OR BSD-2-Clause |
| pluggy | 1.7.0 | Holger Krekel | MIT |
| protobuf | 7.37.1 | protobuf@googlegroups.com | BSD-3-Clause |
| psutil | 7.2.2 | Giampaolo Rodola | BSD-3-Clause |
| pydantic | 2.14.4 | Samuel Colvin | MIT |
| pydantic_core | 2.50.5 | Samuel Colvin | MIT |
| Pygments | 2.21.0 | Georg Brandl | BSD-2-Clause |
| pyreadline3 | 3.6.1 | Gary Bishop, Jack Trainor | BSD-3-Clause |
| PyYAML | 6.0.5 | Kirill Simonov | MIT |
| regex | 2026.9.29 | Matthew Barnett | Apache-2.0 AND CNRI-Python |
| rich | 15.0.0 | Will McGugan | MIT |
| safetensors | 0.8.0 | Nicolas Patry | Apache Software License |
| setuptools | 84.2.1 | Python Packaging Authority | MIT |
| shellingham | 1.5.4 | Tzu-ping Chung | ISC License |
| sympy | 1.14.0 | SymPy development team | BSD |
| tokenizers | 0.23.3 | Nicolas Patry | Apache Software License |
| tomli | 2.5.0 | Taneli Hukkinen | MIT |
| torch | 2.14.1 | PyTorch Team | Apache-2.0 AND Apache-2.0 WITH LLVM-exception AND BSD-2-Cla… |
| torchaudio | 2.11.1 | Soumith Chintala, David Pollack, Sean Naren, Peter Goldsbor… | BSD License |
| tqdm | 4.70.2 | see PyPI | MPL-2.0 AND MIT |
| transformers | 5.20.2 | The Hugging Face team (past and future) with the help of al… | Apache 2.0 License |
| truststore | 0.10.5 | Seth Michael Larson | MIT |
| typer | 0.29.1 | Sebastián Ramírez | MIT |
| typing_extensions | 4.16.0 | Guido van Rossum, Jukka Lehtosalo, Łukasz Langa, Michael Lee | PSF-2.0 |
| typing-inspection | 0.4.5 | Victorien Plot | MIT |

`torch` and `ctranslate2` include the Intel OpenMP runtime (`libiomp5md.dll`), which Intel licenses under the Intel End User License Agreement for Developer Tools. `numpy` includes OpenBLAS (BSD-3-Clause) and the Microsoft Visual C++ runtime.

## Interface

| Package | Version | Author | License |
|---|---|---|---|
| @tauri-apps/api | 2.13.0 | see package | Apache-2.0 OR MIT |
| @tauri-apps/plugin-dialog | 2.9.0 | see package | MIT OR Apache-2.0 |
| @tauri-apps/plugin-opener | 2.7.3 | see package | MIT OR Apache-2.0 |
| @fontsource/inter | 5.3.2 | Google Inc. | OFL-1.1 |
| @fontsource/jetbrains-mono | 5.3.1 | Google Inc. | OFL-1.1 |

## Rust crates

| Crate | Version | Author | License |
|---|---|---|---|
| adler2 | 2.0.1 | Jonas Schievink, oyvindln | 0BSD OR MIT OR Apache-2.0 |
| aho-corasick | 1.1.5 | Andrew Gallant | Unlicense OR MIT |
| alloc-no-stdlib | 3.0.0 | Daniel Reiter Horn | BSD-3-Clause |
| alloc-stdlib | 0.3.0 | Daniel Reiter Horn | BSD-3-Clause |
| anyhow | 1.0.105 | David Tolnay | MIT OR Apache-2.0 |
| base64 | 0.23.1 | Marshall Pierce | MIT OR Apache-2.0 |
| bit-set | 0.11.1 | Alexis Beingessner | Apache-2.0 OR MIT |
| bit-vec | 0.10.2 | Alexis Beingessner | Apache-2.0 OR MIT |
| bitflags | 2.13.2 | The Rust Project Developers | MIT OR Apache-2.0 |
| block-buffer | 0.12.3 | RustCrypto Developers | MIT OR Apache-2.0 |
| brotli | 9.1.6 | Daniel Reiter Horn, The Brotli Authors | BSD-3-Clause AND MIT |
| brotli-decompressor | 6.4.2 | Daniel Reiter Horn, The Brotli Authors | BSD-3-Clause/MIT |
| byteorder | 1.5.1 | Andrew Gallant | Unlicense OR MIT |
| bytes | 1.12.2 | Carl Lerche, Sean McArthur | MIT |
| camino | 1.2.6 | Without Boats, Ashley Williams, Steve Klabnik, Rain | MIT OR Apache-2.0 |
| cargo-platform | 0.3.3 | see crates.io | MIT OR Apache-2.0 |
| cargo_metadata | 0.23.1 | Oliver Schneider | MIT |
| cfb | 0.14.0 | Matthew D. Steele | MIT |
| cfg-if | 1.0.5 | Alex Crichton | MIT OR Apache-2.0 |
| const-oid | 0.10.3 | RustCrypto Developers | Apache-2.0 OR MIT |
| cookie | 0.18.4 | Sergio Benitez, Alex Crichton | MIT OR Apache-2.0 |
| core_maths | 0.1.1 | Robert Bastian | MIT |
| cpufeatures | 0.3.2 | RustCrypto Developers | MIT OR Apache-2.0 |
| crc32fast | 1.5.6 | Sam Rijs, Alex Crichton | MIT OR Apache-2.0 |
| crossbeam-channel | 0.5.17 | see crates.io | MIT OR Apache-2.0 |
| crossbeam-utils | 0.8.23 | see crates.io | MIT OR Apache-2.0 |
| crypto-common | 0.2.2 | RustCrypto Developers | MIT OR Apache-2.0 |
| cssparser | 0.38.0 | Simon Sapin | MPL-2.0 |
| cssparser-macros | 0.7.1 | Simon Sapin | MPL-2.0 |
| ctor | 1.0.15 | Matt Mastracci | Apache-2.0 OR MIT |
| darling | 0.24.1 | Ted Driggs | MIT |
| darling_core | 0.24.1 | Ted Driggs | MIT |
| darling_macro | 0.24.1 | Ted Driggs | MIT |
| deranged | 0.5.9 | Jacob Pratt | MIT OR Apache-2.0 |
| derive_more | 2.1.1 | Jelte Fennema | MIT |
| derive_more-impl | 2.1.1 | Jelte Fennema | MIT |
| digest | 0.11.3 | RustCrypto Developers | MIT OR Apache-2.0 |
| dirs | 7.0.0 | Simon Ochsenreither | MIT OR Apache-2.0 |
| dirs-sys | 0.5.0 | Simon Ochsenreither | MIT OR Apache-2.0 |
| displaydoc | 0.2.7 | Jane Lusby | MIT OR Apache-2.0 |
| dom_query | 0.30.0 | niklak, importcjj | MIT |
| dpi | 0.1.2 | see crates.io | Apache-2.0 AND MIT |
| dtoa | 1.0.11 | David Tolnay | MIT OR Apache-2.0 |
| dtoa-short | 0.3.5 | Xidorn Quan | MPL-2.0 |
| dunce | 1.0.5 | Kornel | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| dyn-clone | 1.0.20 | David Tolnay | MIT OR Apache-2.0 |
| equivalent | 1.0.3 | see crates.io | Apache-2.0 OR MIT |
| erased-serde | 0.4.12 | David Tolnay | MIT OR Apache-2.0 |
| fastrand | 2.5.0 | Stjepan Glavina | Apache-2.0 OR MIT |
| fdeflate | 0.3.7 | The image-rs Developers | MIT OR Apache-2.0 |
| flate2 | 1.1.11 | Alex Crichton, Josh Triplett | MIT OR Apache-2.0 |
| fnv | 1.0.7 | Alex Crichton | Apache-2.0 / MIT |
| foldhash | 0.2.0 | Orson Peters | Zlib |
| fontdb | 0.23.0 | Yevhenii Reizner | MIT |
| form_urlencoded | 1.2.3 | The rust-url developers | MIT OR Apache-2.0 |
| fs4 | 0.13.1 | Dan Burkert, Al Liu | MIT OR Apache-2.0 |
| getrandom | 0.3.4 | The Rand Project Developers | MIT OR Apache-2.0 |
| getrandom | 0.4.4 | The Rand Project Developers | MIT OR Apache-2.0 |
| glob | 0.3.4 | The Rust Project Developers | MIT OR Apache-2.0 |
| hashbrown | 0.12.3 | Amanieu d'Antras | MIT OR Apache-2.0 |
| hashbrown | 0.17.2 | see crates.io | MIT OR Apache-2.0 |
| heck | 0.5.0 | see crates.io | MIT OR Apache-2.0 |
| html5ever | 0.40.1 | The html5ever Project Developers | MIT OR Apache-2.0 |
| http | 1.6.0 | Alex Crichton, Carl Lerche, Sean McArthur | MIT OR Apache-2.0 |
| http-range | 0.1.7 | Luka Zakrajšek | MIT |
| hybrid-array | 0.4.16 | RustCrypto Developers | MIT OR Apache-2.0 |
| ico | 0.6.0 | Matthew D. Steele | MIT |
| icu_collections | 2.4.0 | The ICU4X Project Developers | Unicode-3.0 |
| icu_locale_core | 2.4.0 | The ICU4X Project Developers | Unicode-3.0 |
| icu_normalizer | 2.4.0 | The ICU4X Project Developers | Unicode-3.0 |
| icu_normalizer_data | 2.4.0 | The ICU4X Project Developers | Unicode-3.0 |
| icu_properties | 2.4.0 | The ICU4X Project Developers | Unicode-3.0 |
| icu_properties_data | 2.4.0 | The ICU4X Project Developers | Unicode-3.0 |
| icu_provider | 2.4.0 | The ICU4X Project Developers | Unicode-3.0 |
| ident_case | 1.0.1 | Ted Driggs | MIT/Apache-2.0 |
| idna | 1.1.0 | The rust-url developers | MIT OR Apache-2.0 |
| idna_adapter | 1.2.2 | The rust-url developers | Apache-2.0 OR MIT |
| indexmap | 1.9.3 | see crates.io | Apache-2.0 OR MIT |
| indexmap | 2.15.0 | see crates.io | Apache-2.0 OR MIT |
| infer | 0.22.0 | Bojan | MIT |
| itoa | 1.0.19 | David Tolnay | MIT OR Apache-2.0 |
| json-patch | 5.0.0 | Ivan Dubrov | MIT/Apache-2.0 |
| jsonptr | 0.8.2 | chance dinkins, André Sá de Mello, Oliver Wangler | MIT OR Apache-2.0 |
| keyboard-types | 0.8.3 | Pyfisch | MIT OR Apache-2.0 |
| libc | 0.2.191 | see crates.io | MIT OR Apache-2.0 |
| libloading | 0.8.9 | Simonas Kazlauskas | ISC |
| libm | 0.2.16 | Alex Crichton, Amanieu d'Antras, Jorge Aparicio, Trevor Gro… | MIT |
| litemap | 0.8.3 | The ICU4X Project Developers | Unicode-3.0 |
| lock_api | 0.4.14 | Amanieu d'Antras | MIT OR Apache-2.0 |
| log | 0.4.35 | The Rust Project Developers | MIT OR Apache-2.0 |
| markup5ever | 0.40.0 | The html5ever Project Developers | MIT OR Apache-2.0 |
| memchr | 2.8.4 | Andrew Gallant, bluss | Unlicense OR MIT |
| memmap2 | 0.9.12 | Dan Burkert, Yevhenii Reizner, The Contributors | MIT OR Apache-2.0 |
| mime | 0.3.18 | Sean McArthur | MIT OR Apache-2.0 |
| miniz_oxide | 0.8.9 | Frommi, oyvindln, Rich Geldreich richgel99@gmail.com | MIT OR Zlib OR Apache-2.0 |
| miniz_oxide | 0.9.1 | Frommi, oyvindln, Rich Geldreich richgel99@gmail.com | MIT OR Zlib OR Apache-2.0 |
| muda | 0.22.3 | see crates.io | Apache-2.0 OR MIT |
| new_debug_unreachable | 1.0.6 | Matt Brubeck, Jonathan Reem | MIT |
| num-conv | 0.2.2 | Jacob Pratt | MIT OR Apache-2.0 |
| once_cell | 1.21.4 | Aleksey Kladov | MIT OR Apache-2.0 |
| open | 5.4.5 | Sebastian Thiel | MIT |
| option-ext | 0.2.0 | Simon Ochsenreither | MPL-2.0 |
| parking_lot | 0.12.5 | Amanieu d'Antras | MIT OR Apache-2.0 |
| parking_lot_core | 0.9.12 | Amanieu d'Antras | MIT OR Apache-2.0 |
| percent-encoding | 2.3.2 | The rust-url developers | MIT OR Apache-2.0 |
| phf | 0.14.0 | Steven Fackler | MIT |
| phf_generator | 0.14.0 | Steven Fackler | MIT |
| phf_macros | 0.14.0 | Steven Fackler | MIT |
| phf_shared | 0.14.0 | Steven Fackler | MIT |
| pin-project-lite | 0.2.19 | see crates.io | Apache-2.0 OR MIT |
| plist | 1.10.5 | Ed Barnard | MIT |
| png | 0.18.1 | The image-rs Developers | MIT OR Apache-2.0 |
| potential_utf | 0.1.6 | The ICU4X Project Developers | Unicode-3.0 |
| powerfmt | 0.2.1 | Jacob Pratt | MIT OR Apache-2.0 |
| precomputed-hash | 0.1.1 | Emilio Cobos Álvarez | MIT |
| proc-macro2 | 1.0.107 | David Tolnay, Alex Crichton | MIT OR Apache-2.0 |
| quick-xml | 0.42.0 | see crates.io | MIT |
| quote | 1.0.47 | David Tolnay | MIT OR Apache-2.0 |
| raw-window-handle | 0.6.2 | Osspial | MIT OR Apache-2.0 OR Zlib |
| regex | 1.13.2 | The Rust Project Developers, Andrew Gallant | MIT OR Apache-2.0 |
| regex-automata | 0.4.19 | The Rust Project Developers, Andrew Gallant | MIT OR Apache-2.0 |
| regex-syntax | 0.8.12 | The Rust Project Developers, Andrew Gallant | MIT OR Apache-2.0 |
| rfd | 0.18.0 | Poly | MIT |
| rustc-hash | 2.1.5 | The Rust Project Developers | Apache-2.0 OR MIT |
| same-file | 1.0.6 | Andrew Gallant | Unlicense/MIT |
| schemars | 0.8.22 | Graham Esau | MIT |
| schemars_derive | 0.8.22 | Graham Esau | MIT |
| scopeguard | 1.2.0 | bluss | MIT OR Apache-2.0 |
| selectors | 0.41.0 | The Servo Project Developers | MPL-2.0 |
| semver | 1.0.28 | David Tolnay | MIT OR Apache-2.0 |
| serde | 1.0.230 | Erick Tryzelaar, David Tolnay | MIT OR Apache-2.0 |
| serde-untagged | 0.1.9 | David Tolnay | MIT OR Apache-2.0 |
| serde_core | 1.0.230 | Erick Tryzelaar, David Tolnay | MIT OR Apache-2.0 |
| serde_derive | 1.0.230 | Erick Tryzelaar, David Tolnay | MIT OR Apache-2.0 |
| serde_derive_internals | 0.29.1 | Erick Tryzelaar, David Tolnay | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | see crates.io | MIT OR Apache-2.0 |
| serde_repr | 0.1.21 | David Tolnay | MIT OR Apache-2.0 |
| serde_spanned | 1.1.3 | see crates.io | MIT OR Apache-2.0 |
| serde_with | 3.25.0 | Jonas Bushart, Marcin Kaźmierczak | MIT OR Apache-2.0 |
| serde_with_macros | 3.25.0 | Jonas Bushart | MIT OR Apache-2.0 |
| serialize-to-javascript | 0.1.2 | Chip Reed | MIT OR Apache-2.0 |
| serialize-to-javascript-impl | 0.1.2 | Chip Reed | MIT OR Apache-2.0 |
| servo_arc | 0.5.0 | The Servo Project Developers | MIT OR Apache-2.0 |
| sha2 | 0.11.3 | RustCrypto Developers | MIT OR Apache-2.0 |
| simd-adler32 | 0.3.10 | Marvin Countryman | MIT |
| siphasher | 1.0.5 | Frank Denis | MIT OR Apache-2.0 |
| slotmap | 1.1.1 | Orson Peters | Zlib |
| smallvec | 1.16.7 | The Servo Project Developers | MIT OR Apache-2.0 |
| stable_deref_trait | 1.2.1 | Robert Grosse | MIT OR Apache-2.0 |
| string_cache | 0.11.0 | The Servo Project Developers | MIT OR Apache-2.0 |
| strsim | 0.11.1 | Danny Guo, maxbachmann | MIT |
| syn | 2.0.119 | David Tolnay | MIT OR Apache-2.0 |
| syn | 3.0.10 | David Tolnay | MIT OR Apache-2.0 |
| synstructure | 0.14.0 | Nika Layzell | MIT |
| tao | 0.38.0 | Tauri Programme within The Commons Conservancy, The winit c… | Apache-2.0 |
| tauri | 2.13.1 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| tauri-codegen | 2.8.1 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| tauri-macros | 2.8.1 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| tauri-plugin-dialog | 2.9.0 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| tauri-plugin-fs | 2.8.0 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| tauri-plugin-opener | 2.7.3 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| tauri-runtime | 2.13.1 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| tauri-runtime-wry | 2.14.0 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| tauri-utils | 2.11.1 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| tempfile | 3.27.0 | Steven Allen, The Rust Project Developers, Ashley Mannix, J… | MIT OR Apache-2.0 |
| tendril | 0.5.1 | Keegan McAllister, Simon Sapin, Chris Morgan | MIT OR Apache-2.0 |
| thiserror | 1.0.69 | David Tolnay | MIT OR Apache-2.0 |
| thiserror | 2.0.21 | David Tolnay | MIT OR Apache-2.0 |
| thiserror-impl | 1.0.69 | David Tolnay | MIT OR Apache-2.0 |
| thiserror-impl | 2.0.21 | David Tolnay | MIT OR Apache-2.0 |
| time | 0.3.55 | Jacob Pratt, Time contributors | MIT OR Apache-2.0 |
| time-core | 0.1.9 | Jacob Pratt, Time contributors | MIT OR Apache-2.0 |
| time-macros | 0.2.32 | Jacob Pratt, Time contributors | MIT OR Apache-2.0 |
| tinystr | 0.8.5 | The ICU4X Project Developers | Unicode-3.0 |
| tinyvec | 1.13.3 | Lokathor | Zlib OR Apache-2.0 OR MIT |
| tokio | 1.54.2 | Tokio Contributors | MIT |
| toml | 1.2.3+spec-1.1.0 | see crates.io | MIT OR Apache-2.0 |
| toml_datetime | 1.1.3+spec-1.1.0 | see crates.io | MIT OR Apache-2.0 |
| toml_parser | 1.1.7+spec-1.1.0 | see crates.io | MIT OR Apache-2.0 |
| toml_writer | 1.2.0+spec-1.1.0 | see crates.io | MIT OR Apache-2.0 |
| ttf-parser | 0.25.1 | Caleb Maclennan, Laurenz Stampfl, Yevhenii Reizner, خالد حس… | MIT OR Apache-2.0 |
| typeid | 1.0.3 | David Tolnay | MIT OR Apache-2.0 |
| typenum | 1.20.1 | see crates.io | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | David Tolnay | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-segmentation | 1.14.0 | kwantam, Manish Goregaokar | MIT OR Apache-2.0 |
| url | 2.5.9 | The rust-url developers | MIT OR Apache-2.0 |
| urlpattern | 0.6.0 | the Deno authors, crowlKats | MIT |
| utf8_iter | 1.1.0 | Henri Sivonen | Apache-2.0 OR MIT |
| utf_types | 1.0.0 | Henri Sivonen | Apache-2.0 OR MIT |
| uuid | 1.29.3 | see crates.io | Apache-2.0 OR MIT |
| walkdir | 2.5.1 | Andrew Gallant | Unlicense/MIT |
| web-time | 1.1.0 | see crates.io | MIT OR Apache-2.0 |
| web_atoms | 0.3.0 | The html5ever Project Developers | MIT OR Apache-2.0 |
| webview2-com | 0.39.1 | see crates.io | MIT |
| webview2-com-macros | 0.8.1 | see crates.io | MIT |
| webview2-com-sys | 0.39.1 | see crates.io | MIT |
| win32job | 2.1.0 | Ohad Ravid | MIT OR Apache-2.0 |
| winapi-util | 0.1.11 | Andrew Gallant | Unlicense OR MIT |
| window-vibrancy | 0.8.1 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| windows | 0.62.2 | see crates.io | MIT OR Apache-2.0 |
| windows-collections | 0.3.2 | see crates.io | MIT OR Apache-2.0 |
| windows-core | 0.62.2 | see crates.io | MIT OR Apache-2.0 |
| windows-future | 0.3.2 | see crates.io | MIT OR Apache-2.0 |
| windows-implement | 0.60.2 | see crates.io | MIT OR Apache-2.0 |
| windows-interface | 0.59.3 | see crates.io | MIT OR Apache-2.0 |
| windows-link | 0.101.0 | see crates.io | MIT OR Apache-2.0 |
| windows-link | 0.2.1 | see crates.io | MIT OR Apache-2.0 |
| windows-numerics | 0.3.1 | see crates.io | MIT OR Apache-2.0 |
| windows-result | 0.4.1 | see crates.io | MIT OR Apache-2.0 |
| windows-strings | 0.5.1 | see crates.io | MIT OR Apache-2.0 |
| windows-sys | 0.101.0 | see crates.io | MIT OR Apache-2.0 |
| windows-sys | 0.59.0 | Microsoft | MIT OR Apache-2.0 |
| windows-sys | 0.61.2 | see crates.io | MIT OR Apache-2.0 |
| windows-targets | 0.52.6 | Microsoft | MIT OR Apache-2.0 |
| windows-threading | 0.2.1 | see crates.io | MIT OR Apache-2.0 |
| windows-version | 0.1.7 | see crates.io | MIT OR Apache-2.0 |
| windows_x86_64_msvc | 0.52.6 | Microsoft | MIT OR Apache-2.0 |
| winnow | 1.0.5 | see crates.io | MIT |
| writeable | 0.6.4 | The ICU4X Project Developers | Unicode-3.0 |
| wry | 0.58.2 | Tauri Programme within The Commons Conservancy | Apache-2.0 OR MIT |
| yoke | 0.8.4 | Manish Goregaokar | Unicode-3.0 |
| yoke-derive | 0.8.4 | Manish Goregaokar | Unicode-3.0 |
| zerofrom | 0.1.8 | The ICU4X Project Developers | Unicode-3.0 |
| zerofrom-derive | 0.1.8 | Manish Goregaokar | Unicode-3.0 |
| zerotrie | 0.2.5 | The ICU4X Project Developers | Unicode-3.0 |
| zerovec | 0.11.9 | The ICU4X Project Developers | Unicode-3.0 |
| zerovec-derive | 0.11.7 | Manish Goregaokar | Unicode-3.0 |
| zmij | 1.0.23 | David Tolnay | MIT |

## Windows components

The Microsoft Visual C++ runtime files shipped with Python are redistributable under the Visual Studio license. Microsoft Edge WebView2, which draws the interface, is part of Windows 11; the installer adds it on Windows 10 when it is missing.

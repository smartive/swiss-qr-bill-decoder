## [2.0.9](https://github.com/smartive/swiss-qr-bill-decoder/compare/v2.0.8...v2.0.9) (2027-01-02)


### Bug Fixes

* **deps:** update rust crate thiserror to v2.0.32 ([#290](https://github.com/smartive/swiss-qr-bill-decoder/issues/290)) ([2d561e8](https://github.com/smartive/swiss-qr-bill-decoder/commit/2d561e887c30b6e19d826ee00d5911db01ec759d))

## [2.0.8](https://github.com/smartive/swiss-qr-bill-decoder/compare/v2.0.7...v2.0.8) (2027-01-02)


### Bug Fixes

* **deps:** update rust crate thiserror to v2.0.31 ([#289](https://github.com/smartive/swiss-qr-bill-decoder/issues/289)) ([a5e6ccd](https://github.com/smartive/swiss-qr-bill-decoder/commit/a5e6ccdf8e6c792ad71bada03407053f6ce3c629))

## [2.0.7](https://github.com/smartive/swiss-qr-bill-decoder/compare/v2.0.6...v2.0.7) (2027-01-01)


### Bug Fixes

* **deps:** update rust crate rqrr to v0.12.0 ([#285](https://github.com/smartive/swiss-qr-bill-decoder/issues/285)) ([03e1f83](https://github.com/smartive/swiss-qr-bill-decoder/commit/03e1f83341338f3d5a1c609bfb371c08c9762491))

## [2.0.6](https://github.com/smartive/swiss-qr-bill-decoder/compare/v2.0.5...v2.0.6) (2027-01-01)


### Bug Fixes

* **deps:** update rust crate thiserror to v2.0.30 ([#286](https://github.com/smartive/swiss-qr-bill-decoder/issues/286)) ([6b40ec0](https://github.com/smartive/swiss-qr-bill-decoder/commit/6b40ec0b6c5f49fdd064acb9aeb138b0f24fc6d1))

## [2.0.5](https://github.com/smartive/swiss-qr-bill-decoder/compare/v2.0.4...v2.0.5) (2026-12-31)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.158 ([#283](https://github.com/smartive/swiss-qr-bill-decoder/issues/283)) ([7b72731](https://github.com/smartive/swiss-qr-bill-decoder/commit/7b7273158509273113e6a82ef680f59a040028ee))

## [2.0.4](https://github.com/smartive/swiss-qr-bill-decoder/compare/v2.0.3...v2.0.4) (2026-12-31)


### Bug Fixes

* **deps:** update rust crate thiserror to v2.0.28 ([#284](https://github.com/smartive/swiss-qr-bill-decoder/issues/284)) ([040ff76](https://github.com/smartive/swiss-qr-bill-decoder/commit/040ff76c0b480eb1c9c394a804ce34d24901f854))

## [2.0.3](https://github.com/smartive/swiss-qr-bill-decoder/compare/v2.0.2...v2.0.3) (2026-12-28)


### Bug Fixes

* **deps:** update rust crate thiserror to v2.0.27 ([#282](https://github.com/smartive/swiss-qr-bill-decoder/issues/282)) ([ede8671](https://github.com/smartive/swiss-qr-bill-decoder/commit/ede86713ab4dfafaf742db0860fac3a5dc59fe3b))

## [2.0.2](https://github.com/smartive/swiss-qr-bill-decoder/compare/v2.0.1...v2.0.2) (2026-12-26)


### Bug Fixes

* **deps:** update rust crate thiserror to v2.0.24 ([#279](https://github.com/smartive/swiss-qr-bill-decoder/issues/279)) ([922680f](https://github.com/smartive/swiss-qr-bill-decoder/commit/922680fe607d171abff8b57a42a2a4c2773387df))

## [2.0.1](https://github.com/smartive/swiss-qr-bill-decoder/compare/v2.0.0...v2.0.1) (2026-12-14)


### Performance Improvements

* replace nearest-neighbour resize with fast 2x pixel doubling ([#269](https://github.com/smartive/swiss-qr-bill-decoder/issues/269)) ([df0465a](https://github.com/smartive/swiss-qr-bill-decoder/commit/df0465a8244dfd0653daf06d57e00b8ff289867d))

# [2.0.0](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.5.0...v2.0.0) (2026-12-14)


* feat!: return typed errors and expose public models ([#267](https://github.com/smartive/swiss-qr-bill-decoder/issues/267)) ([83bbc75](https://github.com/smartive/swiss-qr-bill-decoder/commit/83bbc758f6d99377546b21151c86140814658a2b))


### BREAKING CHANGES

* get_qr_bill_data takes only a path and returns
Result<Vec<Result<QRData, ParseError>>, Error>. QRData::new and
Address::new are removed in favour of public fields, and
address_type, currency and reference_type are now enums.

Co-authored-by: Mike <mike@smartive.ch>
Co-authored-by: Claude Opus 5.5 <noreply@anthropic.com>

# [1.5.0](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.4.6...v1.5.0) (2026-12-11)


### Features

* render PDFs natively without ghostscript ([#264](https://github.com/smartive/swiss-qr-bill-decoder/issues/264)) ([b62b709](https://github.com/smartive/swiss-qr-bill-decoder/commit/b62b70992c733da62b1aa1690f07e326fb9b33a6))

## [1.4.6](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.4.5...v1.4.6) (2026-12-09)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.230 ([#260](https://github.com/smartive/swiss-qr-bill-decoder/issues/260)) ([9ab738a](https://github.com/smartive/swiss-qr-bill-decoder/commit/9ab738ad8a9d2e5fcda2b2533717d8a7f86c9634))

## [1.4.5](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.4.4...v1.4.5) (2026-12-07)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.157 ([#256](https://github.com/smartive/swiss-qr-bill-decoder/issues/256)) ([349bb84](https://github.com/smartive/swiss-qr-bill-decoder/commit/349bb84302e2538bebcf4742c6d1a4a680872aa9))

## [1.4.4](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.4.3...v1.4.4) (2026-11-25)


### Bug Fixes

* **deps:** update rust crate clap to v4.6.10 ([#246](https://github.com/smartive/swiss-qr-bill-decoder/issues/246)) ([0e5bd2b](https://github.com/smartive/swiss-qr-bill-decoder/commit/0e5bd2ba82bab2ffd37961d018226063a412ecea))

## [1.4.3](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.4.2...v1.4.3) (2026-11-20)


### Bug Fixes

* **deps:** update rust crate clap to v4.6.9 ([#242](https://github.com/smartive/swiss-qr-bill-decoder/issues/242)) ([9d96ef2](https://github.com/smartive/swiss-qr-bill-decoder/commit/9d96ef2dcdff4af78eaab61ee7d852ecb6925227))

## [1.4.2](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.4.1...v1.4.2) (2026-11-17)


### Bug Fixes

* **deps:** update rust crate clap to v4.6.8 ([#240](https://github.com/smartive/swiss-qr-bill-decoder/issues/240)) ([0318f17](https://github.com/smartive/swiss-qr-bill-decoder/commit/0318f17830e5b7144e837f7bc8dcbb12519064c1))

## [1.4.1](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.4.0...v1.4.1) (2026-10-21)


### Bug Fixes

* **deps:** pin dependencies ([#216](https://github.com/smartive/swiss-qr-bill-decoder/issues/216)) ([63c3040](https://github.com/smartive/swiss-qr-bill-decoder/commit/63c30404b7da60ddc8d93cdb4f04fb475faf2712))

# [1.4.0](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.3.0...v1.4.0) (2026-10-13)


### Bug Fixes

* **ci:** skip crates.io trusted-publishing auth in release workflow ([#209](https://github.com/smartive/swiss-qr-bill-decoder/issues/209)) ([bdb259f](https://github.com/smartive/swiss-qr-bill-decoder/commit/bdb259ffa7d41080eb0b9371c1997313ba6faf53))
* **deps:** update rust crate rqrr to 0.11.0 ([#202](https://github.com/smartive/swiss-qr-bill-decoder/issues/202)) ([357d2a2](https://github.com/smartive/swiss-qr-bill-decoder/commit/357d2a2625b467d810bfe2c2193e4f8911e8d6e5))


### Features

* improve qr detection ([#176](https://github.com/smartive/swiss-qr-bill-decoder/issues/176)) ([b1c15a7](https://github.com/smartive/swiss-qr-bill-decoder/commit/b1c15a7c469f3f6f4ea7c36bde2c15dee44a2e8d))

# [1.3.0](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.55...v1.3.0) (2025-10-31)


### Features

* add billing information support ([#134](https://github.com/smartive/swiss-qr-bill-decoder/issues/134)) ([ca86c82](https://github.com/smartive/swiss-qr-bill-decoder/commit/ca86c82df4d45ef4fe3e0f9f286276793497a0a2))

## [1.2.55](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.54...v1.2.55) (2025-09-24)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.23.0 ([#123](https://github.com/smartive/swiss-qr-bill-decoder/issues/123)) ([1ca811c](https://github.com/smartive/swiss-qr-bill-decoder/commit/1ca811c0aa592f38987d03928f2749cc0787b4b3))

## [1.2.54](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.53...v1.2.54) (2025-09-21)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.226 ([#122](https://github.com/smartive/swiss-qr-bill-decoder/issues/122)) ([9504bbc](https://github.com/smartive/swiss-qr-bill-decoder/commit/9504bbc46dcecdfdb372ff4082e99b32ec59b4ba))

## [1.2.53](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.52...v1.2.53) (2025-09-20)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.48 ([#121](https://github.com/smartive/swiss-qr-bill-decoder/issues/121)) ([f3eed6a](https://github.com/smartive/swiss-qr-bill-decoder/commit/f3eed6a7e3a6a24d5b6cb285699033568066cd6b))

## [1.2.52](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.51...v1.2.52) (2025-09-17)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.225 ([#119](https://github.com/smartive/swiss-qr-bill-decoder/issues/119)) ([35ed871](https://github.com/smartive/swiss-qr-bill-decoder/commit/35ed8717366f455290e320eb745095095467fcb0))

## [1.2.51](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.50...v1.2.51) (2025-09-15)


### Bug Fixes

* **deps:** update serde packages ([#118](https://github.com/smartive/swiss-qr-bill-decoder/issues/118)) ([e146b55](https://github.com/smartive/swiss-qr-bill-decoder/commit/e146b55067ca0fdb7dca90c32a7ba8df937d3b5b))

## [1.2.50](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.49...v1.2.50) (2025-09-14)


### Bug Fixes

* **deps:** update serde packages ([#117](https://github.com/smartive/swiss-qr-bill-decoder/issues/117)) ([f825dde](https://github.com/smartive/swiss-qr-bill-decoder/commit/f825ddebfa3c0e046c6f2a655f6a9784f3339006))

## [1.2.49](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.48...v1.2.49) (2025-09-10)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.22.0 ([#116](https://github.com/smartive/swiss-qr-bill-decoder/issues/116)) ([177abfe](https://github.com/smartive/swiss-qr-bill-decoder/commit/177abfe7ce9898d9cee7394e39f518786592761e))

## [1.2.48](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.47...v1.2.48) (2025-09-07)


### Bug Fixes

* **deps:** update rust crate image to v0.25.8 ([#115](https://github.com/smartive/swiss-qr-bill-decoder/issues/115)) ([f9c0e60](https://github.com/smartive/swiss-qr-bill-decoder/commit/f9c0e605b1f1b953e8ce113e951446337793e61a))

## [1.2.47](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.46...v1.2.47) (2025-09-06)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.47 ([#114](https://github.com/smartive/swiss-qr-bill-decoder/issues/114)) ([14b60ec](https://github.com/smartive/swiss-qr-bill-decoder/commit/14b60eceac2c19a7e46b96b20221df5744cd4946))

## [1.2.46](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.45...v1.2.46) (2025-08-26)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.46 ([#113](https://github.com/smartive/swiss-qr-bill-decoder/issues/113)) ([5f70096](https://github.com/smartive/swiss-qr-bill-decoder/commit/5f700961a79709892704bd8d2a3b60d80f731391))

## [1.2.45](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.44...v1.2.45) (2025-08-20)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.21.0 ([#112](https://github.com/smartive/swiss-qr-bill-decoder/issues/112)) ([a7acd62](https://github.com/smartive/swiss-qr-bill-decoder/commit/a7acd62f5311d7233e9a5235b0d6314e089bd433))

## [1.2.44](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.43...v1.2.44) (2025-08-20)


### Bug Fixes

* **deps:** update rust crate rayon to v1.11.0 ([#111](https://github.com/smartive/swiss-qr-bill-decoder/issues/111)) ([4023111](https://github.com/smartive/swiss-qr-bill-decoder/commit/40231113c169cc676d06746fc114b7bfa8515ebd))

## [1.2.43](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.42...v1.2.43) (2025-08-19)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.45 ([#107](https://github.com/smartive/swiss-qr-bill-decoder/issues/107)) ([4b38f15](https://github.com/smartive/swiss-qr-bill-decoder/commit/4b38f15da755c50c8704189a02d6ab4811ae7f91))

## [1.2.42](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.41...v1.2.42) (2025-08-19)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.143 ([#108](https://github.com/smartive/swiss-qr-bill-decoder/issues/108)) ([ecbee7b](https://github.com/smartive/swiss-qr-bill-decoder/commit/ecbee7b52dfa5c901b896850c7fdc84a0f31b25d))

## [1.2.41](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.40...v1.2.41) (2025-06-10)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.40 ([#105](https://github.com/smartive/swiss-qr-bill-decoder/issues/105)) ([c3e289a](https://github.com/smartive/swiss-qr-bill-decoder/commit/c3e289ab9035d95e47175d1da063630d6878716a))

## [1.2.40](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.39...v1.2.40) (2025-05-28)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.39 ([#104](https://github.com/smartive/swiss-qr-bill-decoder/issues/104)) ([81a6b9b](https://github.com/smartive/swiss-qr-bill-decoder/commit/81a6b9b9f431eeb69641be4911680f74c8045a5a))

## [1.2.39](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.38...v1.2.39) (2025-05-12)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.20.0 ([#102](https://github.com/smartive/swiss-qr-bill-decoder/issues/102)) ([a81ec0f](https://github.com/smartive/swiss-qr-bill-decoder/commit/a81ec0f5467b0a0c5b7e13e2767aac6da2ada602))

## [1.2.38](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.37...v1.2.38) (2025-05-11)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.38 ([#101](https://github.com/smartive/swiss-qr-bill-decoder/issues/101)) ([add1514](https://github.com/smartive/swiss-qr-bill-decoder/commit/add1514e90f4e3158a9432f62c0d4c1c2baab6b1))

## [1.2.37](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.36...v1.2.37) (2025-04-19)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.37 ([#100](https://github.com/smartive/swiss-qr-bill-decoder/issues/100)) ([ad15c76](https://github.com/smartive/swiss-qr-bill-decoder/commit/ad15c7671a8469c81843d94e0ae6d9e255261629))

## [1.2.36](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.35...v1.2.36) (2025-04-12)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.36 ([#98](https://github.com/smartive/swiss-qr-bill-decoder/issues/98)) ([38bbfda](https://github.com/smartive/swiss-qr-bill-decoder/commit/38bbfda2f6517d58bbb4c9df5f6bb73161e3f678))

## [1.2.35](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.34...v1.2.35) (2025-04-01)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.35 ([#96](https://github.com/smartive/swiss-qr-bill-decoder/issues/96)) ([e3764d9](https://github.com/smartive/swiss-qr-bill-decoder/commit/e3764d9f270f5d43395fc9f2a1c668d5cc879029))

## [1.2.34](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.33...v1.2.34) (2025-03-27)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.34 ([#95](https://github.com/smartive/swiss-qr-bill-decoder/issues/95)) ([62cfc9d](https://github.com/smartive/swiss-qr-bill-decoder/commit/62cfc9d39222cb273af5acda134bcb153244b80c))

## [1.2.33](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.32...v1.2.33) (2025-03-26)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.33 ([#94](https://github.com/smartive/swiss-qr-bill-decoder/issues/94)) ([3a43dff](https://github.com/smartive/swiss-qr-bill-decoder/commit/3a43dff1f4199cd173259ff02e2f46ed60800b9b))

## [1.2.32](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.31...v1.2.32) (2025-03-26)


### Bug Fixes

* **deps:** update rust crate image to v0.25.6 ([#93](https://github.com/smartive/swiss-qr-bill-decoder/issues/93)) ([08ad8ea](https://github.com/smartive/swiss-qr-bill-decoder/commit/08ad8ea9df11a09694d9593b7b663f88b2ecf54b))

## [1.2.31](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.30...v1.2.31) (2025-03-19)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.19.1 ([#92](https://github.com/smartive/swiss-qr-bill-decoder/issues/92)) ([74e176b](https://github.com/smartive/swiss-qr-bill-decoder/commit/74e176bbc4ea1c47dcca152d6e3fff786f0baa61))

## [1.2.30](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.29...v1.2.30) (2025-03-14)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.19.0 ([#91](https://github.com/smartive/swiss-qr-bill-decoder/issues/91)) ([9258b0e](https://github.com/smartive/swiss-qr-bill-decoder/commit/9258b0e9ef88b9bb7f4965a0cc8272655db1667a))

## [1.2.29](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.28...v1.2.29) (2025-03-11)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.32 ([#90](https://github.com/smartive/swiss-qr-bill-decoder/issues/90)) ([2fcab81](https://github.com/smartive/swiss-qr-bill-decoder/commit/2fcab816500839ac79e66bc24e4cfd4940b112f1))

## [1.2.28](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.27...v1.2.28) (2025-03-10)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.219 ([#89](https://github.com/smartive/swiss-qr-bill-decoder/issues/89)) ([38d012c](https://github.com/smartive/swiss-qr-bill-decoder/commit/38d012ccd100c82089eb9c8094bf022425f8d6dc))

## [1.2.27](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.26...v1.2.27) (2025-03-07)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.18.0 ([#88](https://github.com/smartive/swiss-qr-bill-decoder/issues/88)) ([05f273a](https://github.com/smartive/swiss-qr-bill-decoder/commit/05f273aa2a2bd68b3f8302890be5e09887fbf3a8))

## [1.2.26](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.25...v1.2.26) (2025-03-03)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.140 ([#86](https://github.com/smartive/swiss-qr-bill-decoder/issues/86)) ([10328f2](https://github.com/smartive/swiss-qr-bill-decoder/commit/10328f2060eb717939f644818e296a095974c37f))

## [1.2.25](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.24...v1.2.25) (2025-02-25)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.31 ([#85](https://github.com/smartive/swiss-qr-bill-decoder/issues/85)) ([6fd7d5c](https://github.com/smartive/swiss-qr-bill-decoder/commit/6fd7d5cf48d349a3eee6fd9113fc022bf61c62dd))

## [1.2.24](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.23...v1.2.24) (2025-02-21)


### Bug Fixes

* **deps:** update serde packages ([#83](https://github.com/smartive/swiss-qr-bill-decoder/issues/83)) ([1005d00](https://github.com/smartive/swiss-qr-bill-decoder/commit/1005d0002dba07d3b4499a58745508ad45c66d1e))

## [1.2.23](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.22...v1.2.23) (2025-02-18)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.17.1 ([#82](https://github.com/smartive/swiss-qr-bill-decoder/issues/82)) ([698690e](https://github.com/smartive/swiss-qr-bill-decoder/commit/698690eec6ec3f8443e096d0bee648255f80006d))

## [1.2.22](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.21...v1.2.22) (2025-02-18)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.30 ([#81](https://github.com/smartive/swiss-qr-bill-decoder/issues/81)) ([38d239c](https://github.com/smartive/swiss-qr-bill-decoder/commit/38d239cf5c66a8a9abb5f269ed5310862e3860c2))

## [1.2.21](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.20...v1.2.21) (2025-02-17)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.17.0 ([#80](https://github.com/smartive/swiss-qr-bill-decoder/issues/80)) ([d37cd6f](https://github.com/smartive/swiss-qr-bill-decoder/commit/d37cd6fc2332ad36faa4f07c68afb51a5e89a4a9))

## [1.2.20](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.19...v1.2.20) (2025-02-12)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.29 ([#79](https://github.com/smartive/swiss-qr-bill-decoder/issues/79)) ([a1ea306](https://github.com/smartive/swiss-qr-bill-decoder/commit/a1ea3061fbc0c16155fb0155affd4d86f3a9d86e))

## [1.2.19](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.18...v1.2.19) (2025-02-04)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.28 ([#78](https://github.com/smartive/swiss-qr-bill-decoder/issues/78)) ([3d791bd](https://github.com/smartive/swiss-qr-bill-decoder/commit/3d791bda5cd1b9c52c2263a238c66a6b692d0e7d))

## [1.2.18](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.17...v1.2.18) (2025-01-29)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.16.0 ([#77](https://github.com/smartive/swiss-qr-bill-decoder/issues/77)) ([ddb179f](https://github.com/smartive/swiss-qr-bill-decoder/commit/ddb179f3aafdaf2278defb727fec32de77818692))

## [1.2.17](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.16...v1.2.17) (2025-01-29)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.27 ([#75](https://github.com/smartive/swiss-qr-bill-decoder/issues/75)) ([74183be](https://github.com/smartive/swiss-qr-bill-decoder/commit/74183beb09c8a2767e5f6812651613f968475e2e))
* **deps:** update rust crate serde_json to v1.0.138 ([#76](https://github.com/smartive/swiss-qr-bill-decoder/issues/76)) ([df958fb](https://github.com/smartive/swiss-qr-bill-decoder/commit/df958fb8ef8c6453d2aa01204e9bbb435cdff009))

## [1.2.16](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.15...v1.2.16) (2025-01-21)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.137 ([#74](https://github.com/smartive/swiss-qr-bill-decoder/issues/74)) ([ee30537](https://github.com/smartive/swiss-qr-bill-decoder/commit/ee3053760c490737252ac50c2c89d9444320edd2))

## [1.2.15](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.14...v1.2.15) (2025-01-10)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.26 ([#72](https://github.com/smartive/swiss-qr-bill-decoder/issues/72)) ([9c5be31](https://github.com/smartive/swiss-qr-bill-decoder/commit/9c5be3166c6b10c84fc58b0a4c4951efda1b3641))

## [1.2.14](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.13...v1.2.14) (2025-01-09)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.24 ([#70](https://github.com/smartive/swiss-qr-bill-decoder/issues/70)) ([6d96b89](https://github.com/smartive/swiss-qr-bill-decoder/commit/6d96b89f1789f8d2a63951fb50e7e93bd8415b43))

## [1.2.13](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.12...v1.2.13) (2025-01-07)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.135 ([#69](https://github.com/smartive/swiss-qr-bill-decoder/issues/69)) ([61243c2](https://github.com/smartive/swiss-qr-bill-decoder/commit/61243c226a95d132288670b302aafa3a7abf862c))

## [1.2.12](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.11...v1.2.12) (2025-01-06)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.15.0 ([#68](https://github.com/smartive/swiss-qr-bill-decoder/issues/68)) ([45a3374](https://github.com/smartive/swiss-qr-bill-decoder/commit/45a33745be5f8faf86a71f6c5310ad4b58f6cdb4))

## [1.2.11](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.10...v1.2.11) (2024-12-28)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.217 ([#67](https://github.com/smartive/swiss-qr-bill-decoder/issues/67)) ([3ac957d](https://github.com/smartive/swiss-qr-bill-decoder/commit/3ac957d16964a5de26669f9feaa570f5f7c3eead))

## [1.2.10](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.9...v1.2.10) (2024-12-22)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.134 ([#66](https://github.com/smartive/swiss-qr-bill-decoder/issues/66)) ([a6e6e8a](https://github.com/smartive/swiss-qr-bill-decoder/commit/a6e6e8aa0686ec11245622e60decf1150c588856))

## [1.2.9](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.8...v1.2.9) (2024-12-11)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.216 ([#64](https://github.com/smartive/swiss-qr-bill-decoder/issues/64)) ([3fb6b40](https://github.com/smartive/swiss-qr-bill-decoder/commit/3fb6b40b9b8fdd9e0bdf2e077c338190e1229785))

## [1.2.8](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.7...v1.2.8) (2024-12-06)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.23 ([#63](https://github.com/smartive/swiss-qr-bill-decoder/issues/63)) ([174e748](https://github.com/smartive/swiss-qr-bill-decoder/commit/174e74831f00c840adc91a4544566c98b406db3f))

## [1.2.7](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.6...v1.2.7) (2024-12-04)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.22 ([#62](https://github.com/smartive/swiss-qr-bill-decoder/issues/62)) ([8e0fa6b](https://github.com/smartive/swiss-qr-bill-decoder/commit/8e0fa6bfc7fb4cc9d7f76f3fc61756dbe25b35c6))

## [1.2.6](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.5...v1.2.6) (2024-11-17)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.133 ([#60](https://github.com/smartive/swiss-qr-bill-decoder/issues/60)) ([5f4e5b4](https://github.com/smartive/swiss-qr-bill-decoder/commit/5f4e5b44d7dcaabd0ef83a129c535f99490c50f3))

## [1.2.5](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.4...v1.2.5) (2024-11-14)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.21 ([#59](https://github.com/smartive/swiss-qr-bill-decoder/issues/59)) ([59dec4d](https://github.com/smartive/swiss-qr-bill-decoder/commit/59dec4d65db650ca237819d6387e09d821143085))

## [1.2.4](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.3...v1.2.4) (2024-11-12)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.215 ([#58](https://github.com/smartive/swiss-qr-bill-decoder/issues/58)) ([1e9fcd3](https://github.com/smartive/swiss-qr-bill-decoder/commit/1e9fcd37e5eada1c78dea879f6cc6539e8f3e068))

## [1.2.3](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.2...v1.2.3) (2024-11-08)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.14.0 ([#57](https://github.com/smartive/swiss-qr-bill-decoder/issues/57)) ([9db9fc2](https://github.com/smartive/swiss-qr-bill-decoder/commit/9db9fc201f9dcd8f464a6689e23619cf40899ccc))

## [1.2.2](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.1...v1.2.2) (2024-11-06)


### Bug Fixes

* **deps:** update rust crate image to v0.25.5 ([6e0eabf](https://github.com/smartive/swiss-qr-bill-decoder/commit/6e0eabf1575084b30ed2f4bf82ac9dfb9c214672))

## [1.2.1](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.2.0...v1.2.1) (2024-10-28)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.214 ([a37bfa5](https://github.com/smartive/swiss-qr-bill-decoder/commit/a37bfa5e8c129f76ca265c24bcb691f7bebb933f))

# [1.2.0](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.27...v1.2.0) (2024-10-26)


### Features

* add clippy to pipeline ([#53](https://github.com/smartive/swiss-qr-bill-decoder/issues/53)) ([e9d3c0c](https://github.com/smartive/swiss-qr-bill-decoder/commit/e9d3c0c187f9aa28a92533dbde494c6d6c705a66))

## [1.1.27](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.26...v1.1.27) (2024-10-22)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.213 ([6f9d17f](https://github.com/smartive/swiss-qr-bill-decoder/commit/6f9d17f9d1d169a7be8e182c5669df6c9649f4aa))

## [1.1.26](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.25...v1.1.26) (2024-10-20)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.132 ([94ef7d7](https://github.com/smartive/swiss-qr-bill-decoder/commit/94ef7d7578914cefda5d7eb13d7a02bdadb5e8c7))

## [1.1.25](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.24...v1.1.25) (2024-10-19)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.131 ([fc1585f](https://github.com/smartive/swiss-qr-bill-decoder/commit/fc1585f00c896ca1812d457a5f6dec1053d8bb7f))

## [1.1.24](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.23...v1.1.24) (2024-10-18)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.129 ([8c2ce23](https://github.com/smartive/swiss-qr-bill-decoder/commit/8c2ce237acbf4e3e13f778babf3d2efffeaaefed))

## [1.1.23](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.22...v1.1.23) (2024-10-18)


### Bug Fixes

* **deps:** update rust crate image to v0.25.4 ([9253a15](https://github.com/smartive/swiss-qr-bill-decoder/commit/9253a152ebe3c4cf66f46efaf8fa8290f5486759))

## [1.1.22](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.21...v1.1.22) (2024-10-16)


### Bug Fixes

* **deps:** update rust crate image to v0.25.3 ([264d0a6](https://github.com/smartive/swiss-qr-bill-decoder/commit/264d0a61f55e43acceb436511e58aab1fdbc6d1d))

## [1.1.21](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.20...v1.1.21) (2024-10-08)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.20 ([23f09ed](https://github.com/smartive/swiss-qr-bill-decoder/commit/23f09ed2633ceed655354aa828797691e21b0849))

## [1.1.20](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.19...v1.1.20) (2024-10-07)


### Bug Fixes

* **deps:** update rust crate rqrr to 0.8.0 ([dc0d500](https://github.com/smartive/swiss-qr-bill-decoder/commit/dc0d500c20d0055d648aa7e73fd83d55da7af86a))

## [1.1.19](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.18...v1.1.19) (2024-10-01)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.19 ([8f25e8b](https://github.com/smartive/swiss-qr-bill-decoder/commit/8f25e8b72ed26db5b0ef9529b05ba4b74228927d))

## [1.1.18](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.17...v1.1.18) (2024-09-29)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.13.0 ([ea98052](https://github.com/smartive/swiss-qr-bill-decoder/commit/ea98052d47b247e1779aefd2b43b07bc68c8db99))

## [1.1.17](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.16...v1.1.17) (2024-09-21)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.18 ([fc7d818](https://github.com/smartive/swiss-qr-bill-decoder/commit/fc7d818c665c658400419c6bc0fddfc526a6f2a9))

## [1.1.16](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.15...v1.1.16) (2024-09-17)


### Bug Fixes

* **deps:** update serde packages ([462f008](https://github.com/smartive/swiss-qr-bill-decoder/commit/462f0082158fb095badd90a3f13ca8192b490596))

## [1.1.15](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.14...v1.1.15) (2024-09-16)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.17 ([939ef15](https://github.com/smartive/swiss-qr-bill-decoder/commit/939ef153e11464c6712829b87a7a44c7da6f970b))

## [1.1.14](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.13...v1.1.14) (2024-08-24)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.209 ([3b48789](https://github.com/smartive/swiss-qr-bill-decoder/commit/3b48789461e660c7df50745db9aa1f790288f5c4))

## [1.1.13](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.12...v1.1.13) (2024-08-24)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.127 ([f50acf2](https://github.com/smartive/swiss-qr-bill-decoder/commit/f50acf24093080e7adfb8a4b3da71f885803acfc))

## [1.1.12](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.11...v1.1.12) (2024-08-16)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.16 ([ff7176b](https://github.com/smartive/swiss-qr-bill-decoder/commit/ff7176bac5b894610dc471d631bd153b2a982f26))

## [1.1.11](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.10...v1.1.11) (2024-08-15)


### Bug Fixes

* **deps:** update serde packages ([3f05164](https://github.com/smartive/swiss-qr-bill-decoder/commit/3f051641645d683bfdf197d208afb19fd5ecbaa3))

## [1.1.10](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.9...v1.1.10) (2024-08-13)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.207 ([0ea449d](https://github.com/smartive/swiss-qr-bill-decoder/commit/0ea449def3f9258d09f1a03dc62a390a9fa8ab75))

## [1.1.9](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.8...v1.1.9) (2024-08-12)


### Bug Fixes

* **deps:** update serde packages ([cc34985](https://github.com/smartive/swiss-qr-bill-decoder/commit/cc34985aefb7cf1bdbc99d6ab56c0a5aee078e1f))

## [1.1.8](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.7...v1.1.8) (2024-08-10)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.15 ([4945117](https://github.com/smartive/swiss-qr-bill-decoder/commit/494511786a2a225361e3bd01ea847fad7bfe1553))

## [1.1.7](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.6...v1.1.7) (2024-08-09)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.14 ([e08eb9b](https://github.com/smartive/swiss-qr-bill-decoder/commit/e08eb9be175bceb26d5e11e5826faf1fca493018))

## [1.1.6](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.5...v1.1.6) (2024-08-08)


### Bug Fixes

* **deps:** update rust crate serde to v1.0.205 ([21a7274](https://github.com/smartive/swiss-qr-bill-decoder/commit/21a72749e310f4424009657d43828a8059ad42bc))

## [1.1.5](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.4...v1.1.5) (2024-08-06)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.12.0 ([d5e8060](https://github.com/smartive/swiss-qr-bill-decoder/commit/d5e80607d0fc38317889c47dfc2e62bae3423861))

## [1.1.4](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.3...v1.1.4) (2024-08-03)


### Bug Fixes

* **deps:** update rust crate tempfile to v3.11.0 ([c590645](https://github.com/smartive/swiss-qr-bill-decoder/commit/c59064561fc0bfa26664242f3ada2c86bac924de))

## [1.1.3](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.2...v1.1.3) (2024-08-02)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.122 ([b6141aa](https://github.com/smartive/swiss-qr-bill-decoder/commit/b6141aafd9d1bd5a87306328499a744e8e0f44ad))

## [1.1.2](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.1...v1.1.2) (2024-08-01)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.13 ([cd8ceee](https://github.com/smartive/swiss-qr-bill-decoder/commit/cd8ceee50423184ede226f85b0445242ffb6dcdb))

## [1.1.1](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.1.0...v1.1.1) (2024-07-30)


### Bug Fixes

* make file extension check case-insensitive ([#22](https://github.com/smartive/swiss-qr-bill-decoder/issues/22)) ([6c314e8](https://github.com/smartive/swiss-qr-bill-decoder/commit/6c314e8f2922c1c023958c45be0b053b633e7d0c))

# [1.1.0](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.0.2...v1.1.0) (2024-07-29)


### Features

* improve qr detection and add jpg support ([#21](https://github.com/smartive/swiss-qr-bill-decoder/issues/21)) ([b06b87c](https://github.com/smartive/swiss-qr-bill-decoder/commit/b06b87c3df2d4c25a408c1afef0e034bbc129f0e))

## [1.0.2](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.0.1...v1.0.2) (2024-07-29)


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.121 ([5505c76](https://github.com/smartive/swiss-qr-bill-decoder/commit/5505c761ef40829dc9094dda9bb29e3429362bee))

## [1.0.1](https://github.com/smartive/swiss-qr-bill-decoder/compare/v1.0.0...v1.0.1) (2024-07-26)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.11 ([09a902a](https://github.com/smartive/swiss-qr-bill-decoder/commit/09a902a3f798969e2b37369f0428c6d90657c849))

# 1.0.0 (2024-07-23)


### Bug Fixes

* **deps:** update rust crate clap to v4.5.10 ([f35bb39](https://github.com/smartive/swiss-qr-bill-decoder/commit/f35bb39565b01f1a9d24cd9afa17250791728ec2))
* **deps:** update rust crate clap to v4.5.8 ([ff160d2](https://github.com/smartive/swiss-qr-bill-decoder/commit/ff160d2d0f862d94feb926d0c91d9f1b14ded9a0))
* **deps:** update rust crate clap to v4.5.9 ([8035d8f](https://github.com/smartive/swiss-qr-bill-decoder/commit/8035d8f22dd071e5c7be4ad79abf6fab6b4adfda))
* **deps:** update rust crate image to v0.25.2 ([3e571e5](https://github.com/smartive/swiss-qr-bill-decoder/commit/3e571e5cf69209bef6fe5658205960c96d729203))
* **deps:** update rust crate serde to v1.0.204 ([1f9d299](https://github.com/smartive/swiss-qr-bill-decoder/commit/1f9d299a428a440a8223975cce61cab8ae9d9e98))
* **deps:** update rust crate serde_json to v1.0.118 ([2e0706a](https://github.com/smartive/swiss-qr-bill-decoder/commit/2e0706a3888964c31a4e7309a221b649ccd3a07a))
* **deps:** update rust crate serde_json to v1.0.119 ([a5551af](https://github.com/smartive/swiss-qr-bill-decoder/commit/a5551af0d7221de32863c7eb30eba7f0de482a6f))
* **deps:** update rust crate serde_json to v1.0.120 ([ec1813d](https://github.com/smartive/swiss-qr-bill-decoder/commit/ec1813d9e381400e1db8e0344f8a087e139184c3))


### Features

* add automatic releases ([#15](https://github.com/smartive/swiss-qr-bill-decoder/issues/15)) ([54b4102](https://github.com/smartive/swiss-qr-bill-decoder/commit/54b4102893e234ab550e8a3044eeee85f4feffed))
* add docker file ([86652a6](https://github.com/smartive/swiss-qr-bill-decoder/commit/86652a617097e7a4c668f1774a70d8dc6f308f53))
* add ghostscript to pipeline ([608a864](https://github.com/smartive/swiss-qr-bill-decoder/commit/608a864b5eff32bece2b2f1ffbd4195e99430226))
* add LICENSE ([9f86242](https://github.com/smartive/swiss-qr-bill-decoder/commit/9f862429ff4de037774629e30d7bd5c58f0cc1af))
* add renovate bot ([6b8cb30](https://github.com/smartive/swiss-qr-bill-decoder/commit/6b8cb3082717e6fc207ce826dccb468a0842dcdb))
* add rust cache to build workflow ([001d9eb](https://github.com/smartive/swiss-qr-bill-decoder/commit/001d9eb84a0ec20ab5dc436c7dc7e823e20ef3de))
* add warning to readme ([dce2e45](https://github.com/smartive/swiss-qr-bill-decoder/commit/dce2e4580803399a699e5b53fcd05b65ddf65e7e))
* create rust.yml ([14ae5b4](https://github.com/smartive/swiss-qr-bill-decoder/commit/14ae5b4d92c2b6f52e1a6ee4d378f8e36ee9e516))
* do not use multi module project ([#12](https://github.com/smartive/swiss-qr-bill-decoder/issues/12)) ([da60c65](https://github.com/smartive/swiss-qr-bill-decoder/commit/da60c65d323b96c87a27fe8792827ddb94a1264f))
* format rust.yml ([6903e1c](https://github.com/smartive/swiss-qr-bill-decoder/commit/6903e1c8eb5b6b7d048d90368bc129f2448d9f15))
* ignore some tests ([06aa555](https://github.com/smartive/swiss-qr-bill-decoder/commit/06aa555bc08a661b9fdbe5655073a742cecf176f))

# 069 · DEEP-ALI i granice stepena — pregled literature (za Dragana)

**Status:** pregled literature za eksperiment 069 · **Grana:** research/069-deep-ali-formalization · **Datum:** 2026-12-22

Ovo je pripremni, obrazovni dokument. Ne menja Rust implementaciju i ne tvrdi nijedan nov rezultat. Cilj je da pre formalizacije razumemo šta je DEEP-ALI, šta su granice stepena, šta je već dokazano u literaturi i koje Lean teoreme iz ovog repozitorijuma možemo ponovo da iskoristimo.

Čita se odozgo: prvo intuicija i brojčani primeri, pa tek onda oznake.

---

## 1. Intuicija: zašto uopšte „izlazimo iz kutije"

Zamisli da prover tvrdi: „imam tabelu brojeva (trag izvršavanja), i ona je zapravo vrednosti nekog polinoma niskog stepena." Verifikator ne vidi ceo polinom, nego samo nekoliko otvorenih tačaka. Problem: lažov može da pošalje tabelu koja **skoro** liči na polinom niskog stepena, a da zapravo to nije. FRI test proverava baš to — koliko je tabela blizu pravog polinoma niskog stepena.

Obična **ALI** provera (algebarsko povezivanje, iz prvih STARK radova) proverava da li trag zadovoljava pravila (AIR) **na tačkama same tabele**. Tu je slabost: provera se radi na istom domenu na kom prover bira vrednosti, pa lažov ima previše prostora. U prvom STARK radu to je davalo pouzdanost (soundness) manju od konstante 1/8 — drugim rečima, lažov je prolazio prečesto da bi to bilo korisno bez mnogo ponavljanja.

**DEEP** je trik: verifikator izabere jednu tačku **z izvan** domena (izvan cele tabele, čak izvan osnovnog polja) i pita provera: „koliko tvoj polinom vredi u z?". Pošto z nije u tabeli, lažov ne može unapred da ga „namesti". Skraćenica DEEP znači *Domain Extending for Eliminating Pretenders* — proširivanje domena da bi se izbacili lažovi (oni koji se „prave" da imaju polinom niskog stepena) ([BGKS19](https://eprint.iacr.org/2019/336)).

Analogija: ako hoćeš da proveriš da li neko zaista zna pravu liniju kroz neke tačke, ne pitaš ga za tačke koje ti je sam pokazao — pitaš ga za vrednost na nekom mestu koje on nije očekivao. Ako laže, teško će da bude dosledan.

---

## 2. DEEP-ALI naspram obične ALI

| | Obična ALI | DEEP-ALI |
|---|---|---|
| Gde se proverava AIR identitet | na tačkama domena (tamo gde je i tabela) | jednom, u slučajnoj tački **z izvan** domena |
| Šta prover šalje dodatno | ništa posebno | vrednosti traga T(z), T(ωz) i kompozicije C(z) u z |
| Kako se te vrednosti vezuju za tabelu | — | preko **DEEP količnika** (X − z u imeniocu), koji ulazi u FRI |
| Pouzdanost koraka povezivanja | konstanta < 1/8 | konstanta proizvoljno blizu 1 |

Ključna ideja DEEP-ALI: umesto da proveri pravilo na mnogo tačaka, verifikator ga proveri **jednom u z**, a zatim pomoću FRI-ja proveri da su vrednosti u z zaista dosledne sa onim što je prover ranije „zaključao" (komitovao). Tako se jedna algebarska provera (identitet u z) i jedan test blizine (FRI) spajaju.

Baš to radi naš `ood` režim iz eksperimenta [066](../experiments/066-ood-air-check.md): verifikator izvuče z iz transkripta posle oba korena, prover pošalje T(z), T(ωz), C(z), a verifikator proveri da kompozicija koju AIR zahteva u z odgovara C(z). Zatim FRI radi na kombinaciji DEEP količnika. **Ovo je poznata tehnika** (ethSTARK, Plonky3 `uni-stark`, Stone, Stwo je svi koriste); 066 je samo primenio i izmerio, bez dokaza pouzdanosti.

---

## 3. Šta su „granice stepena" i zašto su srž problema

Sve počiva na jednoj činjenici o polinomima: **polinom stepena manjeg od n je potpuno određen sa n vrednosti.** Ako je nešto zaista polinom stepena < n, ne može da se „krije"; ako nije, FRI to otkriva.

Zato svaki korak protokola ima svoj budžet stepena. Evo lanca u našem `ood` režimu (n = broj redova traga):

| Objekat | Stepen | Zašto |
|---|---|---|
| Kolona traga T(X) | < n | trag ima n redova; interpolira se u polinom stepena < n |
| Kompozicija C(X) | < n | kod je građen tako da kombinacija AIR članova ostane stepena < n |
| DEEP količnik traga (T(X) − T(z))/(X − z) | ≤ n − 2 | brojilac stepena ≤ n − 1, delimo faktorom stepena 1 |
| DEEP količnik kompozicije (C(X) − C(z))/(X − z) | ≤ n − 2 | isto |
| Kombinacija koju FRI testira | FRI traži stepen < n | terminalni test FRI-ja |

**Tu je „zazor" (slack):** pošten količnik ima stepen ≤ n − 2, dakle < n − 1, a FRI dozvoljava sve do < n. Postoji jedan stepen razlike. Pitanje eksperimenta 069: **da li taj zazor može da iskoristi lažov** — na primer da protura kolonu traga stepena tačno n (koja NIJE stepena < n) tako da ipak prođe? Ako može, to je rupa u pouzdanosti; ako je zazor bezopasan, treba to dokazati; treća mogućnost je dodati masku ili tešnju granicu.

Za poređenje: raniji režim `deep` je baš zbog toga svaki količnik množio maskom (x + γ), čime stepen podiže na tačno očekivani i uz to služi argumentu oporavka (recovery). Režim `ood` to **ne radi**, pa je zazor otvoreno pitanje ([prototype-deep-ali](../experiments/prototype-deep-ali.md), stavka o zazoru; [066](../experiments/066-ood-air-check.md) ograničenje „Degree slack"; stavke 6 i 7 mape puta u README).

### Brojčani primer u F₁₇ (zašto količnik gubi tačno jedan stepen)

Radimo u polju sa 17 elemenata. Neka je n = 4, pa su dozvoljeni polinomi stepena ≤ 3. Uzmimo trag-polinom P(X) = X³ + X + 1 i tačku z = 2 izvan domena.

- P(2) = 8 + 2 + 1 = 11 (mod 17).
- Količnik Q(X) = (P(X) − 11)/(X − 2). Deljenjem: X³ + X − 10 = (X − 2)(X² + 2X + 5) (proveri: (X−2)(X²+2X+5) = X³ + 2X² + 5X − 2X² − 4X − 10 = X³ + X − 10 ✓, a −10 ≡ 7, pa P − 11 ≡ X³ + X − 10 mod 17).
- Dakle Q(X) = X² + 2X + 5, stepen **2 = n − 2**, kao što tabela predviđa.

FRI bi, međutim, prihvatio i nešto stepena do 3 = n − 1. Taj jedan stepen viška je „zazor". Primer pokazuje zašto pošten slučaj uvek pada na n − 2, ali ne dokazuje da je višak bezopasan — to je upravo ono što treba formalno rešiti.

---

## 4. Šta je u literaturi već dokazano (established) a šta su nedokazane premise

**Utvrđeno u literaturi:**
- DEEP tehnika i DEEP-FRI/DEEP-ALI protokoli, sa dokazom da pomeranje tačke van domena podiže pouzdanost ([BGKS19, arXiv 1903.12243](https://arxiv.org/abs/1903.12243), [ePrint 2019/336](https://eprint.iacr.org/2019/336)). Teorema 4.1 („DEEP metod za RS kodove") i konstrukcija DEEP-ALI sa pouzdanošću blizu 1.
- Novija analiza sa više tačaka van domena i granicama blizine do radijusa listovskog dekodiranja ([„DEEP Revisited", ePrint 2026/3053](https://eprint.iacr.org/2026/3053)) — relevantno kao kontekst, ne kao nešto što formalizujemo.
- DEEP-ALI za AIR sisteme sa konkretnim postavljanjem stepena količnik-segmenata ([ePrint 2024/1553](https://eprint.iacr.org/2024/1553)) — izvor za tačne granice; treba pročitati sam rad, pretraga je vratila samo sadržaj.
- ArkLib formalizuje FRI, batched FRI, STIR, WHIR i alate za Reed–Solomon kodove u Lean 4 ([ArkLib](https://github.com/Verified-zkEVM/ArkLib), [blueprint](https://verified-zkevm.github.io/ArkLib/blueprint)). Nisam potvrdio da ima baš teoremu o stepenu DEEP količnika — to treba proveriti u njihovom FRI/coding delu pre nego što išta ponovo pišemo.

**Nedokazane premise (naš teret):**
- Da je zazor od jednog stepena u `ood` bezopasan po pouzdanost (ili da treba maska/tešnja granica). Ovo **nije** dokazano ni u literaturi za našu konkretnu konstrukciju (jedna kompozicija stepena < n, blowup 4, bez maske), ni u ovom repozitorijumu.
- Cela pouzdanost `ood` režima. 066 je izmerio da napad iz 061 pada, ali to nije dokaz granice. Izolovane algebarske leme (poglavlje 6) **ne** daju pouzdanost celog protokola; to moramo jasno razgraničiti.

---

## 5. Koje Lean teoreme iz repozitorijuma možemo ponovo da iskoristimo

Formalizacija 069 treba da pokrije **algebarske identitete i granice stepena za poštenu konstrukciju** (ne celu pouzdanost). Mnogo je već tu:

**[Stark/Deep.lean](../../formal/Stark/Deep.lean)** — jednotačkasti DEEP količnik (najbliže našoj temi):
- `quotientWord`, `rebuild`, `unmaskAt`, `maskMix` — definicije količnika i rekonstrukcije.
- `quotientIdentity` — ako R i H stepena < n poklapaju XD i D na dovoljno tačaka, onda R = X·H.
- `quotientDegree` — rascep: H = 0 ili (n ≥ 2 i deg H ≤ n − 2). **Ovo je tačno ona granica n − 2 iz poglavlja 3.**
- `rebuildDegree`, `atClaim`, `recoverOriginal` — rekonstruisani polinom ima stepen < n, vrednost v u z, i poklapa f na S.

**[Stark/AirScope.lean](../../formal/Stark/AirScope.lean)** — polinomi iščezavanja (zerofier):
- `airVanishing`, `airVanishingDegree` (stepen = |H|), `airVanishingAt/Off`, `airClearAt` (deljenje u tački van domena).

**[Stark/AirIdentity.lean](../../formal/Stark/AirIdentity.lean)** — AIR izrazi i njihove sintaksne granice stepena:
- `airExprDegree`, `airShiftDegree`, `airTraceDegree`, `airTermDegree`, `airCompositionDegree`, `airNumeratorDegree` — baš mašinerija za „kompozicija ostaje stepena < n".
- `airCheck`, `airClearCheck` — provera identiteta u tački.

**[Stark/Folding.lean](../../formal/Stark/Folding.lean)** — FRI preklapanje i stepeni:
- `foldDegree`, `reconstructionDegree` — kako se stepen ponaša pri preklapanju; veza sa „FRI traži stepen < n".

**[Stark/Agreement.lean](../../formal/Stark/Agreement.lean) / [Basic.lean](../../formal/Stark/Basic.lean)** — `mixDegree`, `polynomialIdentity`, `rsDistance`, `uniqueDecoding` — identitet polinoma iz dovoljno tačaka i rastojanje RS koda.

Iz Mathlib-a: `Polynomial.natDegree`/`degree` leme, `Lagrange` interpolacija (već se koristi u `BaseField.lean`), `Polynomial.roots`.

**Zaključak za plan:** najveći deo potrebnih granica stepena već postoji; 069 bi ih spojio u iskaz o poštenoj `ood` konstrukciji (trag < n ⇒ kompozicija < n ⇒ DEEP količnici ≤ n − 2) i eksplicitno izdvojio zazor kao hipotezu, bez tvrdnje o celoj pouzdanosti.

---

## 6. Šta ovo NE pokazuje

- Ne dokazuje pouzdanost `ood`. Granice stepena za poštenog provera su nužne, ne i dovoljne.
- Ne rešava sam zazor od jednog stepena — ovo je samo pregled; rešenje (dokaz bezopasnosti, maska ili tešnja granica) je posao formalizacije u narednim koracima.
- Ne menja Rust kod ni protokol.

---

## Izvori

- DEEP-FRI / DEEP-ALI: [arXiv 1903.12243](https://arxiv.org/abs/1903.12243), [ePrint 2019/336](https://eprint.iacr.org/2019/336), [ar5iv HTML](https://ar5iv.labs.arxiv.org/html/1903.12243)
- DEEP sa više tačaka: [ePrint 2026/3053](https://eprint.iacr.org/2026/3053)
- DEEP-ALI za AIR, granice stepena: [ePrint 2024/1553](https://eprint.iacr.org/2024/1553.pdf)
- ArkLib: [GitHub](https://github.com/Verified-zkEVM/ArkLib), [blueprint](https://verified-zkevm.github.io/ArkLib/blueprint), [lean-lang pregled](https://lean-lang.org/use-cases/arklib)
- U repozitorijumu: [066](../experiments/066-ood-air-check.md), [prototype-deep-ali](../experiments/prototype-deep-ali.md), [phase4/deep-fri.md](../phase4/deep-fri.md), [phase5/deep-formalization.md](../phase5/deep-formalization.md)

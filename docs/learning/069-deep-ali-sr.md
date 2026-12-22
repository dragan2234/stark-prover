# 069 · DEEP-ALI i granice stepena — pregled literature (za Dragana)

**Status:** pregled literature za eksperiment 069 · **Grana:** research/069-deep-ali-formalization · **Datum:** 2026-12-22

Ovo je pripremni, obrazovni dokument. Ne menja Rust implementaciju i ne tvrdi nijedan nov rezultat. Cilj je da pre formalizacije razumemo šta je DEEP-ALI, šta su granice stepena, šta je već dokazano u literaturi i koje Lean teoreme iz ovog repozitorijuma možemo ponovo da iskoristimo.

Čita se odozgo: prvo intuicija i brojčani primeri, pa tek onda oznake.

---

## 1. Intuicija: zašto uopšte „izlazimo iz kutije"

Zamisli da prover tvrdi: „imam tabelu brojeva (trag izvršavanja), i ona je zapravo vrednosti nekog polinoma niskog stepena." Verifikator ne vidi ceo polinom, nego samo nekoliko otvorenih tačaka. Problem: lažov može da pošalje tabelu koja **skoro** liči na polinom niskog stepena, a da zapravo to nije. FRI test proverava baš to — koliko je tabela blizu pravog polinoma niskog stepena.

Obična **ALI** provera (algebarsko povezivanje, iz prvih STARK radova) proverava da li trag zadovoljava pravila (AIR) **na tačkama same tabele**. Tu je slabost: provera se radi na istom domenu na kom prover bira vrednosti, pa lažov ima previše prostora. U prvom STARK radu korak povezivanja je bio siguran samo za male udaljenosti od koda — za parametar blizine manji od otprilike 1/8 rastojanja koda. DEEP taj parametar podiže skoro do punog rastojanja koda. **Pažnja:** to nije verovatnoća greške niti pouzdanost celog protokola; vidi okvir u poglavlju 2.

**DEEP** je trik: verifikator izabere jednu tačku **z izvan** domena (izvan cele tabele, čak izvan osnovnog polja) i pita provera: „koliko tvoj polinom vredi u z?". Pošto z nije u tabeli, lažov ne može unapred da ga „namesti". Skraćenica DEEP znači *Domain Extending for Eliminating Pretenders* — proširivanje domena da bi se izbacili lažovi (oni koji se „prave" da imaju polinom niskog stepena) ([BGKS19](https://eprint.iacr.org/2019/336)).

Analogija: ako hoćeš da proveriš da li neko zaista zna pravu liniju kroz neke tačke, ne pitaš ga za tačke koje ti je sam pokazao — pitaš ga za vrednost na nekom mestu koje on nije očekivao. Ako laže, teško će da bude dosledan.

---

## 2. DEEP-ALI naspram obične ALI

| | Obična ALI | DEEP-ALI |
|---|---|---|
| Gde se proverava AIR identitet | na tačkama domena (tamo gde je i tabela) | jednom, u slučajnoj tački **z izvan** domena |
| Šta prover šalje dodatno | ništa posebno | vrednosti traga T(z), T(ωz) i kompozicije C(z) u z |
| Kako se te vrednosti vezuju za tabelu | — | preko **DEEP količnika** (X − z u imeniocu), koji ulazi u FRI |
| Parametar blizine koji korak povezivanja podnosi | < ~1/8 rastojanja koda | skoro puno rastojanje koda |

Ključna ideja DEEP-ALI: umesto da proveri pravilo na mnogo tačaka, verifikator ga proveri **jednom u z**, a zatim pomoću FRI-ja proveri da su vrednosti u z zaista dosledne sa onim što je prover ranije „zaključao" (komitovao). Tako se jedna algebarska provera (identitet u z) i jedan test blizine (FRI) spajaju.

Baš to radi naš `ood` režim iz eksperimenta [066](../experiments/066-ood-air-check.md): verifikator izvuče z iz transkripta posle oba korena, prover pošalje T(z), T(ωz), C(z), a verifikator proveri da kompozicija koju AIR zahteva u z odgovara C(z). Zatim FRI radi na kombinaciji DEEP količnika. **Ovo je poznata tehnika** (ethSTARK, Plonky3 `uni-stark`, Stone, Stwo je svi koriste); 066 je samo primenio i izmerio, bez dokaza pouzdanosti.

### Tri različite stvari koje ne treba mešati

Brojevi „1/8" i „blizu 1" iz literature lako se pogrešno pročitaju. Treba razlikovati:

1. **Garancija redukcije (reduction guarantee).** Koliko daleko od koda (koliki parametar blizine δ) korak povezivanja/ALI sme da „pokrije" a da ostane siguran. Baš ovde DEEP pomera granicu sa ~1/8 rastojanja koda na skoro celo rastojanje. **Veće je bolje.** Ovo je svojstvo *redukcije*, ne celog dokaza.
2. **Rastojanje koda (code distance).** Čisto svojstvo Reed–Solomon koda: minimalno rastojanje = 1 − stopa, Johnsonova granica, radijus jednoznačnog dekodiranja. Ne zavisi ni od kakvog protokola i gornja je granica za δ iz tačke 1.
3. **Pouzdanost celog protokola (end-to-end soundness).** Verovatnoća da lažov ubedi verifikatora u netačan iskaz kada se sve složi: AIR, DEEP, FRI, ponavljanje upita, Fiat–Shamir. **Manje je bolje** (to je verovatnoća greške). Ni „1/8" ni „blizu 1" se ne odnose na ovo.

Eksperiment 069 se bavi isključivo delom koji prethodi svemu ovome: **granicama stepena za poštenu konstrukciju**. To nije nijedna od tri gornje tvrdnje; to je nužan preduslov da bi one uopšte imale smisla. Formulacije „1/8 → blizu 1" iznad su iz apstrakta BGKS19; tačan režim nije potvrđen iz tela rada (čitano preko sažetka pretrage, ne doslovno).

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
- DEEP tehnika i DEEP-FRI/DEEP-ALI protokoli, sa dokazom da pomeranje tačke van domena podiže pouzdanost ([BGKS19, arXiv 1903.12243](https://arxiv.org/abs/1903.12243), [ePrint 2019/336](https://eprint.iacr.org/2019/336)). Teorema 4.1 („DEEP metod za RS kodove") i konstrukcija DEEP-ALI koja **parametar blizine** koraka povezivanja podiže sa ~1/8 na skoro celo rastojanje koda (garancija redukcije, ne pouzdanost celog protokola — vidi okvir u poglavlju 2).
- Novija analiza sa više tačaka van domena i granicama blizine do radijusa listovskog dekodiranja ([„DEEP Revisited", ePrint 2026/3053](https://eprint.iacr.org/2026/3053)) — relevantno kao kontekst, ne kao nešto što formalizujemo.
- **„STARK-based Signatures from the RPO Permutation"** (Atapoor, Delpech de Saint Guilhem, Al Kindi; IACR CiC, tom 3, br. 2, 2026; = [ePrint 2024/1553](https://eprint.iacr.org/2024/1553), [CiC PDF](https://cic.iacr.org/p/3/2/38/pdf), DOI 10.62056/absgbn-3y). Ranije sam ga, na osnovu sažetka pretrage, pogrešno opisao kao „DEEP-ALI za AIR sa količnik-segmentima" — naslov je o **šemi potpisa**, ali rad **sadrži potpunu DEEP-ALI konstrukciju nad AIR** (Goldilocks polje) i baš nama relevantne granice stepena. WebFetch vraća 403; pročitano u pregledaču (Sekcija 4, strane 14–16). Ključno:
  - **Stepen količnika** (jedn. 2): `d_q = max_i { d_i·(β|H| − 1) − |H_i| }`, gde je β ZK-naduvavanje, d_i stepen ograničenja i, a H_i njegov skup iščezavanja.
  - Količnik se **deli na segmente** q_j stepena < ℓ (jedn. 3), i svaki se dopunjava slučajnim polinomom (t_i) tako da (prema odeljku 4.2.3, pročitano doslovno) **svaki segment q̂_j ima stepen < β|H|** — isti prag koji FRI testira (d = β|H|). To je drugačiji projektni izbor od našeg `ood`. **Ne tvrdim** da segmentisanje samo po sebi „uklanja zazor" — to zavisi od analize pouzdanosti (član ε_2 u Teoremama 2/3), koju nisam reprodukovao. Nisam pronašao prikazanu jednačinu (6).
  - **DEEP tačka van domena** (4.3, Protokol 2, BCR+19): tvrdnje ŵ_i(z), ŵ_i(g·z) i q̂_j(z), plus maska R(X) ∈ G[X]^{<β|H|−1}. Struktura ŵ_i(z), ŵ_i(g·z) je ista kao naše T(z), T(ωz); q̂_j(z) odgovara našem C(z) (ali segmentisano).
  - Verifikator prihvata akko batched-FRI (prag d = β|H|) prihvati **i** OOD tvrdnje zadovolje jedn. (2) u tački upita r (uz rekonstrukciju q(r) preko jedn. 4) — analogno našem `expected_composition(z) == C(z)` (Izlaz, str. 14).
  - **Teorema 2** (RbR pouzdanost, režim listovskog dekodiranja, dokaz Dodatak B.1) i **Teorema 3** (RbR pouzdanost, režim jednoznačnog dekodiranja, dokaz Dodatak B.2): round-by-round greška ε = max{ε_1,…,ε_k} za Protokol 1 (Teorema 3: ε_k = ((1+ρ⁺)/2)^{n_FRI}, ρ⁺ = (β|H|+2)/|D|). **Obe su pouzdanost, ne ZK** — savršena HVZK se dokazuje zasebno u odeljku 4. (Ranije sam pogrešno napisao da je Teorema 2 HVZK.) Lanac redukcija vodi do EUF potpisa (Teorema 7).
  - **Ne prenosi se direktno** na naš `ood`: njihove premise (ZK-naduvavanje β po jedn. 5, segmentisanje koje tačno puni budžet < β|H|, maska R, stopa ρ⁺=(β|H|+2)/|D|, režim jednoznačnog dekodiranja, njihov Protokol 1/2) upravo su mehanizmi koji uklanjaju zazor — a mi ih ne primenjujemo. Rad nam, međutim, pokazuje jedno čisto rešenje našeg otvorenog pitanja: **popuniti FRI budžet tačno** (ili maskom, kao `deep`, ili segmentisanjem, kao ovde), umesto da ostane n−2 < stepen < n.
- ArkLib (Lean 4) formalizuje FRI i batched FRI (ROADMAP: „Complete", zavise samo od standardnih Lean aksioma), proximity gap i alate za Reed–Solomon kodove, uključujući listovsko dekodiranje do Johnsonove granice (`ReedSolomon.listDecodable_reedSolomon`), Schwartz–Zippel, i kvocijent po iščezavajućem polinomu Z_H („Quotient Zero Test", honest q = f/Z_H, stepen ≤ d − |H|). Pod STIR komponentama ROADMAP navodi i **„out-of-domain sampling, quotienting and combination"** kao završene, ali bez vidljivih iskaza teorema; sam STIR protokol i njegova round-by-round pouzdanost još nisu formalizovani, a WHIR nije. **Nisam našao** DEEP-ALI/DEEP-FRI, konstrukciju (f(x)−f(z))/(x−z), ni teoremu o zazoru stepena za našu konkretnu postavku. Zaključak: ArkLib pokriva generički FRI/proximity (to ne dupliramo), ali ne rešava naš honest-degree problem ni zazor; to pišemo u sopstvenom modelu. ([ArkLib](https://github.com/Verified-zkEVM/ArkLib), [blueprint](https://verified-zkevm.github.io/ArkLib/blueprint), [ROADMAP](https://github.com/Verified-zkEVM/ArkLib/blob/main/ROADMAP.md))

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

## 5b. Šta smo na kraju formalno dokazali (rezultati 069)

Napravili smo novi Lean modul [`formal/Stark/Ood.lean`](../../formal/Stark/Ood.lean) sa **pet teorema**, sve proverene u Lean jezgru (`lake build && bash verify.sh` prolazi, izlaz 0; revizija pokazuje da svaka zavisi samo od `propext`, `Quot.sound`, `Classical.choice` — bez `sorry`, bez `admit`, bez novih aksioma). Ukratko, intuitivno:

1. **`oodQuotientDegree` — DEEP količnik skida tačno jedan stepen.** Ako trag `T` ima stepen < n i uzmemo bilo koju tačku `w` van domena, onda `w` jeste koren polinoma `T − T(w)` (jer u `w` on daje nulu), pa je `(X − w)` deli. Preostali činilac (sam količnik) ima stepen ≤ n − 2. Ključna poenta koju si tražio: ovo važi za `w = z` i za pomerenu tačku `w = ωz` **istom** teoremom — „pomeranje" je samo druga tačka u kojoj računamo, ne pomeranje polinoma. Ovo je polinomska verzija sa imeniocem `(X − w)`; postojeća `quotientDegree` je „word" model sa `R = X·H` (goli `X`) i ne prenosi se doslovno, zato je dokazano iznova.
2. **`oodCombinationDegree` — mešanje ne diže stepen.** Bilo koja fiksna linearna kombinacija `∑ λᵢ·Qᵢ` polinoma stepena ≤ d i dalje ima stepen ≤ d. (Honesni DEEP spoj je upravo takav zbir sa d = n − 2.)
3. **`oodCompositionDegree` — kompozicija je *količnik*, ne brojilac.** Postojeća `airNumeratorDegree` kaže da **brojilac** (`airNumerator`) ima stepen < 2n. Ali ono što komitujemo je kompozicija `C` definisana sa `C · Z_H = brojilac`. Pošto `Z_H` (poništavač domena) ima tačno stepen n, deljenje spušta 2n na n, pa `C` ima stepen < n. Ovim smo razdvojili tri objekta koje si naznačio: **količnik** traga/kompozicije (≤ n − 2), **brojilac** (< 2n) i komitovana **kompozicija** (< n).
4. **`oodHonestCombinationDegree` — sklopljen lanac (dodato posle kritike).** Ako je svaki `Qᵢ` bukvalno DEEP količnik traga `Tᵢ` stepena < n u svojoj tački `wᵢ` (pretpostavka je *jednačina*, ne zdravo-za-gotovo uzeta granica stepena), onda ceo spoj ima stepen ≤ n − 2. Ovde granicu ≤ n − 2 **izvodimo** iz stepena tragova i prosleđujemo je u `oodCombinationDegree` — dakle honesna granica je dokazana za stvarne DEEP količnike, ne pretpostavljena.
5. **`oodIdentityAtZ` — pošten prover prolazi verifikatorovu proveru u z.** Uz eksplicitne pretpostavke `z ∉ H`, svaki scope ⊆ H (pa je `Z_scope(z) ≠ 0`) i pošteni **tačkasti** identitet `(C · Z_H)(z) = airNumerator(z)`, honesni redovi i kompozicija zadovoljavaju `airCheck` u tački `z`. Ovo je tačno **obrnut smer** od tačkaste `airClearCheck` (ona ide provera ⟹ očišćeni identitet, tj. smer pouzdanosti); dokaz je množenje sa `Z_H(z) ≠ 0` i čišćenje svakog scope-a preko `airClearAt`. Nema pretpostavke o stepenu traga; identitet `hid` je honesna konstrukcija (uzet kao hipoteza), ne dokaz postojanja iz AIR-a.
6. **`oodHonestWithinFriBudget` — zazor, eksplicitno.** Honesni spoj pada na stepen ≤ n − 2, dakle < n. Par (≤ n − 2, < n) čini zazor vidljivim: levu stranu dokazujemo, a to da prazninu (n − 2, n) nijedna varalica ne može popuniti **ne** dokazujemo — to je otvorena obaveza (vidi L9).

Napomena: nezavisni kritičar (svež kontekst, Sonnet) pregledao je modul. Potvrdio je da je Lean tačan i nije prazan (npr. da `oodQuotientDegree` stvarno pokriva `ωz`, i da je `oodCompositionDegree` o količniku a ne o brojiocu). Na osnovu njegovih primedaba dodao sam sklopljeni lanac (teorema 4), oslabio `oodIdentityAtZ` na tačkasti identitet i na `scope ⊆ H`, i precizirao da su `oodQuotientDegree` i polinomski model („bilo koje `w`"), a `hid` hipoteza a ne postojanje.

Registrovano u [docs/claims.md](../claims.md): **F20** (dokazano, opseg: pošten prover + stepen + jedan identitet, ne pouzdanost) i **L9** (ograničenje: zazor je samo iskaz o kompletnosti). Rust nije menjan.

---

## 6. Šta ovo NE pokazuje

- Ne dokazuje pouzdanost `ood`. Granice stepena za poštenog provera su nužne, ne i dovoljne.
- Ne rešava sam zazor od jednog stepena — ovo je samo pregled; rešenje (dokaz bezopasnosti, maska ili tešnja granica) je posao formalizacije u narednim koracima.
- Ne menja Rust kod ni protokol.

---

## Izvori

- DEEP-FRI / DEEP-ALI: [arXiv 1903.12243](https://arxiv.org/abs/1903.12243), [ePrint 2019/336](https://eprint.iacr.org/2019/336), [ar5iv HTML](https://ar5iv.labs.arxiv.org/html/1903.12243)
- DEEP sa više tačaka: [ePrint 2026/3053](https://eprint.iacr.org/2026/3053)
- STARK potpisi iz RPO (DEEP-ALI nad AIR, granice stepena, Teorema 3): [ePrint 2024/1553](https://eprint.iacr.org/2024/1553), [CiC PDF](https://cic.iacr.org/p/3/2/38/pdf)
- ArkLib: [GitHub](https://github.com/Verified-zkEVM/ArkLib), [blueprint](https://verified-zkevm.github.io/ArkLib/blueprint), [lean-lang pregled](https://lean-lang.org/use-cases/arklib)
- U repozitorijumu: [066](../experiments/066-ood-air-check.md), [prototype-deep-ali](../experiments/prototype-deep-ali.md), [phase4/deep-fri.md](../phase4/deep-fri.md), [phase5/deep-formalization.md](../phase5/deep-formalization.md)

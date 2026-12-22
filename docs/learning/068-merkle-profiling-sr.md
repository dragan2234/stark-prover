# 068 · Profilisanje Merkle komitmenata (objašnjenje na srpskom)

Ovo je obrazovna beleška uz [eksperiment 068](../experiments/068-merkle-profiling.md). Čitaocu je poznato: trace → polinom, nizak stepen, osnovni FRI, Merkle stabla i Fiat–Shamir. Ostalo je objašnjeno ovde.

## Šta smo pitali

Prover svaki put komituje nekoliko Merkle stabala: stablo trace-a, stablo kompozicije i po jedno stablo za svaki FRI sloj. Pitali smo tri stvari:

1. Koliko vremena i memorije odlazi na Merkle korake, odvojeno od FRI savijanja?
2. Može li "streaming" generisanje multiproof-a (zajedničkih autentifikacionih putanja) da smanji memoriju ili latenciju?
3. Može li se kodiranje listova ubrzati, a da dokaz ostane **bajt-po-bajt isti**?

## Šta znači "četiri limba"

Vrednosti u kvartičnom proširenju polja imaju četiri koordinate ("limba") u BabyBear polju. List stabla kompozicije i svakog FRI sloja je zato red od četiri elementa. List stabla trace-a za Fibonacci ima dva elementa.

Listovi se heširaju kao bajtovi `[0, indeks, limbovi...]`. Za 21 bajt (četiri limba) BLAKE3 treba jedan poziv. Kod je do sada za redove duže od tri limba koristio "streaming" heš (`Hasher` sa više `update` poziva), a samo kraće redove jednim pozivom `blake3::hash`. Zato su četvorolimbna stabla, kojih ima više od polovine svih listova, išla sporijim putem.

## Šta smo izmerili

Na 2²⁰ redova Fibonaccija (`ext`):

| Korak | Udeo vremena dokazivanja |
|---|---:|
| Merkle komitmenti | **76,6%** (3.307 od 4.321 ms) |
| Kompozicija | 14,4% |
| FRI savijanje | 4,2% |
| LDE trace-a | 3,2% |
| Kodiranje dokaza (putanje, frontier) | **0,01%** |

Dakle, skoro sve je heširanje. Unutrašnji čvorovi koštaju najviše: ulaz je 65 bajtova, što su **dva** BLAKE3 bloka od po 64 bajta, pa je to oko 150 ns po čvoru. Listovi su sledeći.

Kodiranje putanja i frontier-a traje oko 0,1 ms po stablu, a cela faza kodiranja najviše oko 1 ms po dokazu. Zato se tu ništa ne može dobiti, bez obzira na to kako je napisano.

## Šta je uspelo, a šta nije

**C (uspelo): list jednim pozivom.** Za redove do 16 limbova bajtovi se upisuju u jedan bafer na steku i heširaju jednim pozivom. Heš je isti jer su bajtovi isti. Stablo sa četiri limba je 19% brže, a dokazivanje Fibonaccija na 2²⁰ oko 9,7% brže u oba režima (`ext` i `extmp`). VM dobija −2,9% do −5,2%, ali je ta procena nesigurna (u tri od četiri ćelije redosled merenja menja rezultat za više od 1 procentnog poena).

**B (nije uspelo): streaming frontier.** Frontier se računa direktno iz sačuvanih heševa, bez putanje po ključu i bez mape po nivou. Komponenta je 65% brža, ali to je 45 mikrosekundi po stablu, odnosno oko 0,43 ms po `extmp` dokazu koji traje 4,3 sekunde (0,01%). U Fibonacciju je ta binarna datoteka bila i 1% do 2% sporija, a sporiji je bio i njen korak komitmenta, koji frontier ni ne poziva. Uzrok nije utvrđen i ne pripisujemo ga ničemu (A/A kontrola je samo jedna ćelija i ne isključuje taj efekat). B odbacujemo samo zato što je cela faza kodiranja ispod 0,04% vremena dokazivanja.

**Memorija.** Prvobitna tvrdnja K4, da je nijedan kandidat ne menja, **oborena je** ponovljenim merenjem bez swapa: razlike su veće od interkvartilnog raspona baseline-a (0,02 do 0,04 MiB), što je bio unapred zapisan uslov za obaranje. Praktično su zanemarljive, najviše 0,05%. Granicu od 1% za praktični značaj izabrali smo tek posle merenja, pa je to samo tumačenje, a ne preregistrovan kriterijum. Stablo čuva 64 bajta heševa po listu (svi nivoi), što je oko 79% vrha memorije. To nisu putanje, nego digesti, i nijedan kandidat ih ne dira. Postojeća opcija `low-memory` (blokovi od 256 listova) spušta vrh sa 908 na 328 MiB uz oko +1,4% vremena, ali to je informativno merenje na četiri para.

## Kako čitati statistiku

Svako merenje je **par**: baseline i kandidat, svaki u svežem procesu, naizmeničnim redosledom (da toplota i keš ne favorizuju stalno istog). Za svaki par računamo promenu 100·(kandidat/baseline − 1). Prikazujemo **medijanu** promena i 95% bootstrap interval za medijanu. "Interval ne sadrži nulu" znači da efekat nije šum, ne da je veliki. A/A kontrola (dve kopije iste binarne datoteke) pokazuje nivo šuma: +0,2% [−0,2; +1,2].

## Ograničenja koja treba znati

- Prvo merenje je rađeno pod pritiskom memorije (oko 9 GB swapa). Fibonacci na 2²⁰ je zatim ponovljen bez swapa, sa svih 16 parova u oba režima, i dobitak je potvrđen. VM merenja nisu ponovljena.
- Nije merena `parallel` ni Metal varijanta.
- Ništa se ne menja u protokolu, transkriptu, formatu dokaza ni pravilima verifikacije. Posle ponovljenog merenja (2¹⁶ i 2¹⁸, uz otvoren Chrome i pun swap) C je postao podrazumevan, a stari put se vraća opcijom `merkle-legacy-leaf`. Merenje za VM treba ponoviti na mirnoj mašini.

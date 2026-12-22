# Small-batch cost comparison

All figures are planning estimates in USD for the first study. The [active supply](supply/README.md) adds two IC substitutions and six placements. The [staged USB circuit](wired/README.md) and custom holder still need component selection and pricing. The [inputs](cost.py) and [full breakdown](costs.csv) let a builder replace assumptions with quotations. No files went to fabricators. Reuse the [electronics BOM](../parts.csv) and [mechanical list](../../cad/materials.csv) for the reference. For the three ISP1907 projects the generated BOM changes U1 only.

Each entry gives **cash per batch / cost per finished unit including labor**. This example includes the manual USB shield tabs. All rows count two hand-soldered key switches. The last five rows budget the same hypothetical second protected input to isolate differences in packing. They still lack detailed circuit and holder designs.

| Radio, layers and cells | 3 built, 3 populated | 3 built, 5 populated | 10 built | 50 built |
| --- | ---: | ---: | ---: | ---: |
| ISP1807, four, one CR2032 | 237 / 88 | 295 / 107 | 573 / 64 | 2,549 / 57 |
| ISP1807, two, one CR2032 | 227 / 84 | 285 / 104 | 553 / 62 | 2,449 / 55 |
| ISP1907-HT, four, one CR2032 | 229 / 85 | 280 / 102 | 543 / 61 | 2,401 / 54 |
| ISP1907-HT, two, one CR2032 | 219 / 81 | 270 / 99 | 523 / 59 | 2,301 / 52 |
| ISP2053, four, two CR1632 across | 258 / 96 | 319 / 117 | 638 / 72 | 2,867 / 65 |
| ISP2053, four, two CR2025 stacked | 261 / 98 | 322 / 118 | 652 / 74 | 2,950 / 67 |
| ISP2053, four, two CR2032 stacked | 263 / 98 | 324 / 118 | 660 / 75 | 2,987 / 68 |
| ISP2053, four, two CR2032 deeper stack | 267 / 100 | 328 / 120 | 672 / 76 | 3,048 / 69 |
| ISP2053, four, two CR2032 across | 275 / 102 | 336 / 122 | 693 / 78 | 3,151 / 71 |

**The module change saves about $2.97 per populated board.** The two-layer assumption saves $2 per bare board. Changing both saves $18.91 cash for three complete units with three boards populated. The modeled USB and power failures outweigh that saving. No redesign or certification labor is included.

## Price inputs

These are public catalog observations from the study. Prices, stock, currency, packaging and shipping country can change. The smallest listed quantity is one unit unless specified. Recheck distributor stock and assembly minimums before relying on any row.

- The three Insight SiP inputs use flat cut-tape prices from Mouser for [ISP1807-LR-RS](https://www.mouser.com/en/c/embedded-solutions/wireless-rf-modules/bluetooth-modules-802151/?minimum+operating+temperature=-+40+C&pg=3&sort=supply+voltage+-+min&supply+voltage+-+min=1.7+V) at $13.65, [ISP1907-HT-RS](https://www.mouser.com/en/ProductDetail/Insight-SiP/ISP1907-HT-RS?qs=%252B6g0mu59x7IrA1pu0nYsVw%3D%3D) at $10.68 and [ISP2053-AX-RS](https://www.mouser.com/en/ProductDetail/Insight-SiP/ISP2053-AX-RS?qs=pBJMDPsKWf1vrfOoG2vJ6g%3D%3D) at $15.25.
- DigiKey tiers for 1, 10 and 25 pieces apply to [STM32WB5MMG](https://www.digikey.com/en/products/detail/stmicroelectronics/STM32WB5MMGH6TR/13592597) and [DA14695MOD](https://www.digikey.com/en/products/detail/renesas-electronics-corporation/DA14695MOD-00F3200C/21266123). The STM32 listing had no stock in the reviewed snapshot. Prices are comparisons only.
- The six [220 µF reservoirs](https://www.digikey.com/en/products/detail/murata-electronics/GRM31CR60J227ME11L/490-13970-1-ND/6155800) cost $4.41 per board at 18 pieces and $3.14 at 300 pieces. Quantity tiers also apply to [U2](https://www.digikey.com/en/products/detail/texas-instruments/TPS70933DBVR/3767550), [U3](https://www.digikey.com/en/products/detail/texas-instruments/TPS3899PL16DSERQ1/15666781), [U4](https://www.digikey.com/en/products/detail/texas-instruments/TPS22917DBVR/8539916) and [SW3](https://www.digikey.com/en/products/detail/c-k/PCM12SMTR/1640125).
- For the single cell use the [Keystone](https://www.digikey.com/en/products/detail/keystone-electronics/110TR/4499392) and [Harwin](https://www.digikey.com/en/products/detail/harwin-inc/S7121-42R/3131085) contacts. Price [CR1632](https://www.digikey.com/en/products/detail/panasonic-energy/CR1632/269743) by tier. Allow $1 per loose CR2032 or CR2025. Round the switches up to [packs of five](https://shop.beekeeb.com/products/chocv2-key-switch-deep-sea-mini) at $3.40.

## Unquoted assumptions

- Buy at least five bare boards. Allow $1.50 per two-layer board or $3.50 per four-layer board, scaled by board width for the outboard supports or depth for the extended blank. The deeper stack scales the original stack’s printed cost by 38.5 / 36.5 and bare board cost by 32.92 / 30.92. Allow $40 setup and stencil, $0.035 per placement and $30 combined freight per batch. The board needs a 2.4 mm stack, finished holes and a small module pattern. Published introductory pricing does not establish the cost for these boards.
- Allocate $0.85 to J1, $0.22 per diode, $0.29 per FET, $0.035 per resistor and $0.09 per other capacitor. Allow $15 per seven-piece printed set, multiplied by 1.08 to 1.38 for larger bases, and $2.50 for fasteners, insulation, fitted parts and feet. These figures include no verified material or finish quote.
- A two-cell carrier replaces both PCB contacts with a $2.50 row or $3 stacked tray. For a second protected path allow an additional diode, resistor, four sensing resistors and capacitor, $0.75 in total. Alternatives allow 9 parts / $1.50 for either slot, 11 / $2.30 with a selector and 15 / $4.25 for a regulated pair. These placeholders measure cost sensitivity only. New radios can add clock capacitors, change the power chain and require new tooling. Use the matrix as a common reference until these changes have a tested BOM.
- At $20/hour, allow 20 minutes of setup per batch plus 16 minutes per working device for the four key switch joints, shims, assembly, inspection and testing. Add five minutes for a flat carrier or six for a stack. Solder and supplies add $0.25 per unit. Existing tools are assumed. Include four more hand joints only if the assembler can omit USB shield soldering while retaining all USB signal and power joints.
- At an assumed $1.50 per populated board to solder the shield, three minutes of extra work plus $0.20 supplies and rework per finished device save $1.30 cash or $0.30 including labor when populated quantity equals finished quantity. Break-even is $26/hour. With five populated for three units, cash saved is $6.90 across the three units, or $46/hour, leaving the two spare boards with unsoldered shields. If the assembler charges the same price either way, keep the factory process.
- The sensitivity column varies the unquoted boards, setup, assembly, shell, tray, extra circuit, freight and supplies together by ±30%. It is a scenario change, not a confidence interval. Exclude tax, customs, rejected assemblies beyond the stated allowance and one-time engineering work. Cost differences smaller than this sensitivity need real quotes.

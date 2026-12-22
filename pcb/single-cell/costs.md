# Prototype and small-batch costs

The CR2032 keeps the simplest contact arrangement. At ten units, keeping the existing screws and using two layers gives **$63.07 per finished device** with labor. Allow another $2.67 for the captive fastener trial. The larger CR2450 with revised contacts, captive screws and 226 Ω protection adds about $4.34 per device over the comparable CR2032. Neither path has electrical clearance for fabrication.

Each figure is **batch cash / cost per finished unit including labor**, in USD. The first two columns show what happens if a shop will populate three boards or requires five. Assume at least five bare boards. The extra two assemblies in the second column have no manual finishing. The two-layer option is a cost target. Existing copper, antenna return, USB impedance and manufacturing rules would need to be checked on each new outline.

| Cell and supply | Layers | Screws | 3 built, 3 populated | 3 built, 5 populated | 10 built | 50 built |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| CR2032, reference | 2 | Ordinary | 230 / 85.22 | 288 / 104.41 | 561 / 63.07 | 2,485 / 56.16 |
| CR2032, reference | 2 | Captive | 236 / 87.89 | 294 / 107.07 | 581 / 65.74 | 2,585 / 58.83 |
| CR2032, reference | 4 | Captive | 246 / 91.32 | 304 / 110.51 | 601 / 67.80 | 2,688 / 60.89 |
| CR2032, active | 2 | Captive | 240 / 89.12 | 300 / 109.12 | 590 / 66.64 | 2,625 / 59.64 |
| CR2450, 226 Ω | 2 | Captive | 249 / 92.39 | 307 / 111.66 | 624 / 70.08 | 2,802 / 63.17 |
| CR2450, 226 Ω and converter | 2 | Captive | 264 / 97.13 | 326 / 119.57 | 672 / 74.82 | 3,039 / 67.91 |

[All 1,008 cost cases](batch.csv) include the two-layer and four-layer options for each body, circuit, quantity and closure. Rows pair every size with every circuit to isolate the cost difference. These are hypothetical combinations. The 226 Ω examples are only electrical candidates for specific CR2450 parts, and still need a revised resistor rating. The table excludes a redesigned USB circuit.

## Inputs

- [The model](batch.py) starts from the [architecture budget](../architecture/costs.md) and [electronics BOM](../parts.csv). It holds the ISP1807-LR and hand assembly assumptions constant. Include the key switches, manual USB shield soldering, inspection, supplies, setup and $20/hour labor. If factory shield soldering is already included, there may be no saving from hand work.
- Scale bare board price by the [CAD blank area](fit/motion.json) relative to 951.512 mm². Use a $15 printed set scaled by the ratio of body volumes. The assumed captive pair adds $2 in materials and two minutes of fitting per device. The PET strip, its attachment and any extra rework for custom screws have no quote and are excluded. Certification, engineering, taxes and import duties are excluded too.
- [Loose cell estimates](prices.csv) are representative single packs for each size. Volume tiers apply where shown. Missing pack pricing leaves the total blank, with cash excluding cells still available. A price and a discharge curve may refer to different brands. These US listings do not establish local stock.
- For thick cells use [Keystone 122TR](https://www.digikey.com/en/products/detail/keystone-electronics/122TR/5872904) at $0.45, $0.375 and $0.3484 for 1, 10 and 25 pieces respectively. The trial [MAX40203AUK+T](https://www.digikey.com/en/products/detail/analog-devices-inc-maxim-integrated/MAX40203AUK-T/10447227) uses $1.20, $0.869 and $0.7864 plus two $0.09 capacitors in place of one $0.22 diode. Placement costs $0.035. The higher-power resistor adds an assumed $0.10. Converter parts add an assumed $4.50 with seven additional placements for the converter circuit and steering diode.
- The [holder-only differences](holders.csv) compare the two contacts to Keystone [1060](https://www.digikey.com/en/products/detail/keystone-electronics/1060/303556), [3034](https://www.digikey.com/en/products/detail/keystone-electronics/3034/4499289), [3008](https://www.digikey.com/en/products/detail/keystone-electronics/3008/2137861) and [3009](https://www.digikey.com/en/products/detail/keystone-electronics/3009/512450). Hold the last recorded quantity tier through 50. All four had [mechanical interference](fit/holders.json), so no savings are credited.

These are planning inputs and distributor snapshots. No quotation was requested and no order was placed.

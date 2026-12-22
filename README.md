# Page Turner

A two-key Bluetooth LE and USB-C keyboard for e-readers. The default keys are ← and →.

[H4 design review](pcb/cr2032/output/pdf/review.pdf) · [Watch the film](cad/media/film.mp4) · [3D model](pcb/cr2032/model/page-turner.blend) · [Gallery](cad/) · [PCB trials](pcb/cr2032/) · [Firmware trial](pcb/cr2032/firmware/)

![Page Turner H4 with USB-C and the power slider](pcb/cr2032/model/views/assembled.png)

**Fabrication is on hold.** The H4 engineering model uses two captive screws and a removable base for one replaceable CR2032. USB-C carries data and power without charging the cell. The updated film, six portraits and [local viewer](website/) show this 91-part assembly.

The [six routed layouts](pcb/cr2032/boards/) share the revision C circuit. All [four new supplies](pcb/cr2032/power/) improved modeled USB-only power. Fast Bluetooth reconnect, usable battery life and primary-cell isolation still need work. No new power circuit has been released for a board.

[Six months on a single coin cell](pcb/single-cell/) · [Radio, shell and two-cell comparison](pcb/architecture/) · [Validation results and rerun instructions](validation/) · [Circuit limits](pcb/README.md#electrical-limits) · [New setup gesture](firmware/README.md#startup-and-recovery) · [Service plate and fit](cad/verification.md)

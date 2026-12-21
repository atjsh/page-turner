"""Build just the local command-line solvers. Run explicitly before offline checks."""

import hashlib
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

ATLC = "https://deb.debian.org/debian/pool/main/a/atlc/atlc_4.6.1.orig.tar.bz2"
ATLC_HASH = "0ad8f9bb2a9c59ed452ffd8fdbad85a53d0c3022e69d479caa4ab9c0a6841321"
KICAD = "https://raw.githubusercontent.com/KiCad/kicad-source-mirror/10.0.9/common/transline_calculations/"
KICAD_HASHES = {
    "coupled_microstrip.h": "86f42f122935b234761442d9291e3a933c221d74360e7b6dbc48b95e71a10a8d",
    "microstrip.h": "65ffe756c50c0a8991981414115696d47a7b2b45dca0ba2140935f7abc729c6a",
    "transline_calculation_base.h": "dc0d65cf136e117dd05f8d97640b286e9a50bc1863bd4fa4378a1fc78eb9edda",
    "units.h": "e1c16d0ada9b5691bdd128875205c3d7d45facd4c30bd5d330ef82fd059e4899",
    "coupled_microstrip.cpp": "68e377f0b373c7da48a48e9113ff82a000fefc534dfb413b1134d1c8c21e69d2",
    "microstrip.cpp": "bbc553dd9f74217b868d3025e10a418df2b9bd898e9ad20bc8fc421e86a2a277",
    "transline_calculation_base.cpp": "9a21f6653653559ab0bbe4719aab6f38db2aac1487fd068042e5fd3102d2d56a",
}

# Supply parameters in SI units to KiCad's actual calculator, without the GUI.
DRIVER = """
#include <iostream>
#include <transline_calculations/coupled_microstrip.h>

int main() {
    using P = TRANSLINE_PARAMETERS;
    double w,s,h,t,dk;
    while (std::cin>>w>>s>>h>>t>>dk) {
        COUPLED_MICROSTRIP calc;
        calc.SetParameter(P::PHYS_WIDTH,w*1e-3);
        calc.SetParameter(P::PHYS_S,s*1e-3);
        calc.SetParameter(P::H,h*1e-3);
        calc.SetParameter(P::T,t*1e-3);
        calc.SetParameter(P::EPSILONR,dk);
        calc.SetParameter(P::PHYS_LEN,0.015);
        calc.SetParameter(P::H_T,1.0);
        calc.SetParameter(P::FREQUENCY,1e8);
        calc.SetParameter(P::SIGMA,5.8e7);
        calc.SetParameter(P::MURC,1.0);
        calc.SetParameter(P::ROUGH,0.0);
        calc.SetParameter(P::TAND,0.02);
        calc.Analyse();
        auto result=calc.GetAnalysisResults().at(P::Z_DIFF);
        if (result.second!=TRANSLINE_STATUS::OK || !std::isfinite(result.first)) return 1;
        std::cout << result.first << std::endl;
    }
}
"""


def download(url, path, expected):
    subprocess.run(
        ["curl", "-fsSL", "--max-time", "60", "--retry", "3", url, "-o", path],
        check=True,
    )
    if hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        raise RuntimeError(f"Checksum mismatch for {url}")


def setup(base):
    base.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=base) as work:
        tmp = Path(work)
        core = tmp / "transline_calculations"
        core.mkdir()
        for name, digest in KICAD_HASHES.items():
            download(KICAD + name, core / name, digest)
        driver = tmp / "calc.cpp"
        driver.write_text(DRIVER)
        subprocess.run(
            [
                "c++",
                "-std=c++20",
                "-O2",
                "-I",
                tmp,
                driver,
                *sorted(core.glob("*.cpp")),
                "-o",
                tmp / "calc",
            ],
            check=True,
        )
        archive = tmp / "atlc.tar.bz2"
        download(ATLC, archive, ATLC_HASH)
        with tarfile.open(archive) as source:
            source.extractall(tmp, filter="data")
        src = tmp / "atlc-4.6.1"
        subprocess.run(
            [
                "./configure",
                "--prefix=" + str(base / "atlc"),
                "CFLAGS=-O2 -std=gnu99 -Wno-error=implicit-function-declaration -fcommon",
            ],
            cwd=src,
            check=True,
        )
        subprocess.run(["make", "-C", "src", "atlc"], cwd=src, check=True)
        for binary, dest in (
            (tmp / "calc", base / "kicad-z/calc"),
            (src / "src/atlc", base / "atlc/bin/atlc"),
        ):
            dest.parent.mkdir(exist_ok=True, parents=True)
            binary.replace(dest)


if __name__ == "__main__":
    setup(Path(os.environ.get("VALIDATION_TOOLS", "var/validation")).resolve())

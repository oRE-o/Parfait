"""Read export_psd_fixture outputs with the optional, independent psd-tools package.

Run locally with psd-tools 1.28.0. No network, user artwork or product dependency.
"""
import argparse
from importlib.metadata import version
from pathlib import Path

from psd_tools import PSDImage
from psd_tools.api.utils import get_transparency_index, has_transparency
from psd_tools.constants import Resource


def check(directory: Path) -> None:
    rgba = (directory / "expected.rgba").read_bytes()
    assert len(rgba) == 7 * 5 * 4
    matte = [
        bytes(
            (rgba[i + c] * rgba[i + 3] + 255 * (255 - rgba[i + 3]) + 127) // 255
            for i in range(0, len(rgba), 4)
        )
        for c in range(3)
    ]
    for name in (
        "layered.psd", "flattened.psd", "selection-layered.psd", "selection-flat.psd"
    ):
        image = PSDImage.open(directory / name)
        saved = name.startswith("selection-")
        assert (image.width, image.height) == (7, 5), name
        assert image.channels == (6 if saved else 4), name
        # Use the independent decoder, not Parfait's import/export round trip.
        planes = image._record.image_data.get_data(image._record.header)
        assert planes[:3] == matte, name
        assert planes[3] == rgba[3::4], name
        assert has_transparency(image) and get_transparency_index(image) == 3, name
        if saved:
            assert list(image.image_resources.get_data(Resource.ALPHA_NAMES_UNICODE)) == [
                "Whole region", "영역 🖌"
            ], name
            assert list(image.image_resources.get_data(Resource.ALPHA_IDENTIFIERS)) == [1, 2], name
            assert b"".join(planes[4:]) == (directory / "expected.selections").read_bytes(), name
        print(f"{name}: {image.channels} channels; exact RGB/transparency/selection planes OK")
    print(f"Independent decoder: psd-tools {version('psd-tools')}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    check(parser.parse_args().directory)

from __future__ import annotations
import datetime
import xml.etree.ElementTree as ET
from pathlib import Path
FIXED_TIME = datetime.datetime(2026, 1, 1, tzinfo=datetime.timezone.utc)
ZIP_TIME = (2026, 1, 1, 0, 0, 0)
CORE_PROPERTY_NAMESPACES = {
    "cp": "http://schemas.openxmlformats.org/package/2006/metadata/core-properties",
    "dc": "http://purl.org/dc/elements/1.1/",
    "dcterms": "http://purl.org/dc/terms/",
    "dcmitype": "http://purl.org/dc/dcmitype/",
    "xsi": "http://www.w3.org/2001/XMLSchema-instance",
}
DRAWINGML_NS = "http://schemas.openxmlformats.org/drawingml/2006/main"
OFFICE_REL_NS = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
PACKAGE_REL_NS = "http://schemas.openxmlformats.org/package/2006/relationships"
WORD_NS = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
for prefix, namespace in CORE_PROPERTY_NAMESPACES.items():
    ET.register_namespace(prefix, namespace)
ENTRYPOINT = Path(__file__).with_name('generate-multi-format-corpus.py')

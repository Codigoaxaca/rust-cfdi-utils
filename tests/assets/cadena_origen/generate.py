"""Genera los XML sintéticos y las referencias con xsltproc desde este checkout."""

from os import environ
from pathlib import Path
import re
from subprocess import run
from xml.etree import ElementTree as ET

HERE = Path(__file__).resolve().parent
SAT = HERE.parents[2] / "resources/sat/www.sat.gob.mx"
XSL = "{http://www.w3.org/1999/XSL/Transform}"
CFDI = "http://www.sat.gob.mx/cfd/"
RET = "http://www.sat.gob.mx/esquemas/retencionpago/"
TFD = "http://www.sat.gob.mx/TimbreFiscalDigital"
UNKNOWN = "{urn:prueba}"
STYLES = {
    f"{CFDI}{major} Comprobante {version}": SAT / (
        f"sitio_internet/cfd/{major}/cadenaoriginal_{version.replace('.', '_')}"
        f"/cadenaoriginal_{version.replace('.', '_')}.xslt"
    )
    for major, version in [(3, "3.2"), (3, "3.3"), (4, "4.0")]
} | {
    f"{RET}{major} Retenciones {major}.0": SAT / f"esquemas/retencionpago/{major}/retenciones.xslt"
    for major in [1, 2]
} | {
    f"{TFD} TimbreFiscalDigital 1.0": SAT / "sitio_internet/timbrefiscaldigital/cadenaoriginal_TFD_1_0.xslt",
    f"{TFD} TimbreFiscalDigital 1.1": SAT / "sitio_internet/cfd/TimbreFiscalDigital/cadenaoriginal_TFD_1_1.xslt",
}

def qname(name, namespaces):
    if ":" not in name:
        return name
    prefix, local = name.split(":")
    return f"{{{namespaces[prefix]}}}{local}"

def sheets(path):
    parser = ET.iterparse(path, events=["start-ns", "start", "end"])
    namespaces = {}
    for event, data in parser:
        if event == "start-ns":
            namespaces[data[0]] = data[1]
        elif event == "start" and parser.root is None and data.tag == XSL + "stylesheet":
            root_namespaces = dict(namespaces)
    for child in parser.root:
        if child.tag == XSL + "include":
            href = child.attrib["href"]
            file = SAT.parent / re.sub(r"^https?://", "", href) if "://" in href else path.parent / href
            yield from sheets(file.resolve())
        elif child.tag == XSL + "template":
            yield child, root_namespaces

def all_templates(path):
    templates = {}
    complements = set()
    for template, ns in sheets(path):
        if "match" in template.attrib:
            match = template.attrib["match"]
            tag = qname(match, ns)
            templates[tag] = (template, ns)
            if match != "/" and not tag.startswith(("{"+CFDI, "{"+RET+"2}")):
                complements.add(tag)
    return templates, complements

def make_sample(style, tag, version, sparse):
    templates, complements = all_templates(style)
    root = ET.Element(tag, {"Version": version})
    populated = set()
    optional = set()
    required = set()

    def template(node):
        if node in populated or node.tag not in templates:
            return
        populated.add(node)
        rule, ns = templates[node.tag]
        block(node, rule, ns)

    def select(node, expression, ns, optional_field=False):
        if expression in (".", "./*"):
            return node
        if expression.startswith(".//"):
            expression = expression[3:]
        elif expression.startswith("./"):
            expression = expression[2:]
        for step in expression.split("/"):
            if step.startswith("@"):
                name = qname(step[1:], ns)
                if name not in node.attrib:
                    node.set(name, f"  {name.lower()}   dato\tú  ")
                (optional if optional_field else required).add((node, name))
                return None
            child_tag = qname(step, ns)
            child = node.find(child_tag)
            node = ET.SubElement(node, child_tag) if child is None else child
        return node

    def block(node, instructions, ns):
        for op in instructions:
            name = op.tag.removeprefix(XSL)
            if name in ("apply-templates", "for-each"):
                expression = op.attrib["select"].strip()
                if expression == "./*":
                    continue
                child = select(node, expression, ns)
                if name == "apply-templates":
                    template(child)
                else:
                    block(child, op, ns)
            elif name == "call-template":
                for arg in op:
                    select(node, arg.attrib["select"].strip(), ns, op.attrib["name"] == "Opcional")
            elif name in ("if", "when"):
                test = op.attrib["test"]
                equality = re.fullmatch(r"\./@([\w]+)='([^']+)'", test)
                if equality:
                    field, wanted = equality.groups()
                    node.set(field, wanted)
                    required.add((node, field))
                else:
                    select(node, test, ns)
                block(node, op, ns)
            elif name in ("choose", "otherwise"):
                block(node, op, ns)
            else:
                raise ValueError(f"Instrucción inesperada en el generador: {name}")

    template(root)
    complemento = root.find(tag.split("}")[0] + "}Complemento")
    # Primero crea raíces de complementos. Así cada documento conserva las
    # relaciones padre/hijo de las rutas XPath siempre que exista una ruta.
    selected = set()
    for tag in complements:
        rule, ns = templates[tag]
        for op in rule.iter():
            value = op.attrib.get("select", "").strip()
            value = value.removeprefix("./").lstrip("/")
            if value not in ("", "*", ".") and not value.startswith(("@", "$")):
                selected.update(qname(step, ns) for step in value.split("/") if not step.startswith("@"))
    for tag in sorted(complements - selected):
        template(ET.SubElement(complemento, tag))
    for tag in sorted(complements - {node.tag for node in populated}):
        # Incluye también patrones sin ruta desde la raíz del complemento.
        template(ET.SubElement(complemento, tag))

    unknown = ET.SubElement(complemento, UNKNOWN + "Desconocido")
    unknown.text = " texto sin regla "
    ET.SubElement(unknown, UNKNOWN + "Anidado").text = " también "
    ET.SubElement(unknown, UNKNOWN + "Anidado").tail = " fin "
    if sparse:
        for node, name in optional - required:
            del node.attrib[name]
    expected_profile = {templates[tag][0].attrib["match"] for tag in complements}
    expected_profile.update({"Requerido", "Opcional", "ManejaEspacios"})
    return root, expected_profile

def xsltproc(style, document, profile=False):
    options = ["--profile"] if profile else []
    result = run(["xsltproc", "--nonet", *options, str(style), str(document)], capture_output=True,
                 env={**environ, "XML_CATALOG_FILES": str(HERE / "local/catalog.xml")})
    if result.returncode:
        raise RuntimeError(result.stderr.decode())
    if profile:
        table = re.split(r"^ +Total +", result.stderr.decode().split("number ", 1)[1], maxsplit=1, flags=re.M)[0]
        names = set(re.findall(r"^\s*\d+\s+(\S+)\s+\d+\s+\d+\s+\d+\s*$", table, re.M))
        return result.stdout, names
    return result.stdout

def sample(name, style, tag, version, sparse=False):
    xml, expected_profile = make_sample(style, tag, version, sparse)
    file = HERE / f"{name}.xml"
    ET.indent(xml)
    ET.ElementTree(xml).write(file, encoding="utf-8", xml_declaration=True)
    output, names = xsltproc(style, file, profile=True)
    missing = expected_profile - names
    if missing:
        raise AssertionError(f"Plantillas sin ejecutar en {name}: {sorted(missing)}")
    file.with_suffix(".txt").write_bytes(output)

def stylesheet_for(doc):
    root = ET.parse(doc).getroot()
    if root.tag.startswith("{"):
        ns, local = root.tag[1:].split("}", 1)
        version = root.attrib.get("Version", root.attrib.get("version"))
        style = STYLES.get(f"{ns} {local} {version}")
        if style is not None:
            return style
    return HERE / "local/ejemplo.test/texto.xslt"

def main():
    for name, ns, tag, version in [
        ("cfdi33", CFDI + "3", "Comprobante", "3.3"),
        ("cfdi40", CFDI + "4", "Comprobante", "4.0"),
        ("retenciones20", RET + "2", "Retenciones", "2.0"),
    ]:
        style = STYLES[f"{ns} {tag} {version}"]
        for suffix, sparse in [("todos", False), ("sin-opcionales", True)]:
            sample(f"{name}-{suffix}", style, f"{{{ns}}}{tag}", version, sparse)

    # La regla raíz de este complemento queda desplazada por la raíz del CFDI.
    # Se cubre aparte con una hoja que comparte las utilerías originales.
    vehicle_style = HERE / "local/ejemplo.test/vehiculousado.xslt"
    vehicle = HERE / "vehiculousado.xml"
    cfdi = ET.parse(HERE / "cfdi40-todos.xml").getroot()
    node = cfdi.find(".//{http://www.sat.gob.mx/vehiculousado}VehiculoUsado")
    node.tail = None
    ET.ElementTree(node).write(vehicle, encoding="utf-8", xml_declaration=True)
    output, names = xsltproc(vehicle_style, vehicle, profile=True)
    assert "/" in names and "vehiculousado:VehiculoUsado" in names
    vehicle.with_suffix(".txt").write_bytes(output)

    cfd10_style = SAT / "sitio_internet/cfd/1/cadenaoriginal_1_0/cadenaoriginal_1_0.xsl"
    (HERE / "cfd10.txt").write_bytes(xsltproc(cfd10_style, HERE / "cfd10.xml"))
    for name in ("tfd10", "tfd11"):
        file = HERE / f"{name}.xml"
        file.with_suffix(".txt").write_bytes(xsltproc(stylesheet_for(file), file))
    for file in sorted(HERE.parent.rglob("*.xml")):
        if file.is_relative_to(HERE):
            continue
        path = HERE / "referencias" / file.relative_to(HERE.parent).with_suffix(".txt")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(xsltproc(stylesheet_for(file), file))

if __name__ == "__main__":
    main()

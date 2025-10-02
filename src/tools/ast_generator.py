# import
import re
import sys

# constants (edit to change output)
IMPORTS = [
    "use crate::token::{Literal as Lit, Token};"
]

EXPR = """trait Expr{}"""

TYPES = [
    "Binary: Expr left, Token operator, Expr right;",
    "Grouping: Expr expression;",
    "Literal: Lit value;",
    "Unary: Token operator, Expr right;"
]

# ------------- do not edit below -------------

# parse output path
if len(sys.argv) != 2:
    print("Usage: generate_ast <output directory>")
    exit(64)
output_dir = sys.argv[1]

# open file
with open(output_dir, "w") as f:
    # write imports
    f.write("\n".join(IMPORTS) + "\n\n")

    # write Expr trait
    f.write(EXPR + "\n\n")

    # parse types
    for typ in TYPES:

        # get type name
        name = re.findall(r"\w+(?=:)", typ)

        # get type fields
        fields = re.findall(r"(\w+).(\w+)[,;]", typ)

        # write name
        f.write("struct " + name[0])

        # write Expr trait if needed
        if "Expr" in typ:
            f.write("<E: Expr>")
        f.write(" {\n")

        # write fields
        for field in fields:
            (field_type, field_name) = field
            f.write("\t" + field_name.lower() + ": ")

            # if type is Expr write E
            # else write type
            if field_type == "Expr":
                f.write("E")
            else:
                f.write(field_type)
            f.write(",\n")
        f.write("}\n\n")

# file closed by context manager

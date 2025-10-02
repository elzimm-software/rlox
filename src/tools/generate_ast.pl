# pragma
use strict;
use warnings;

# constants (edit to change output)
use constant IMPORTS => (
    q|use crate::token::{Literal as Lit, Token};|
);

use constant EXPR => <<END;
trait Expr{}
END


use constant TYPES => (
    q|Binary: Expr left, Token operator, Expr right;|,
    q|Grouping: Expr expression;|,
    q|Literal: Lit value;|,
    q|Unary: Token operator, Expr right;|
);

# ------------- do not edit below -------------

# parse output path
if ($#ARGV != 0) {
    print "\nUsage: generate_ast <output directory>\n";
    exit 64;
}
my $output_dir = $ARGV[0];

# open file
open my $f, '>', $output_dir or die $!;

# write imports
print $f join("\n", IMPORTS) . "\n\n";

# write Expr trait
print $f EXPR . "\n";

# parse types
foreach my $type (TYPES) {

    # get type name
    my $name;
    if ($type =~ /(\w+):/) {
        $name = $1;
    } else {
        die "Invalid type string name: $type";
    }

    # get type fields
    my @fields;
    my $no_match = 1;
    while ($type =~ /(\w+).(\w+)[,;]/g) {
        $no_match = 0;
        unshift @fields, [ $2, $1 ];
    }
    if ($no_match == 1) {
        die "Invalid type string field: $type";
    }

    # write name
    print $f "struct $name";

    # write Expr trait if used
    if ($type =~ /Expr/) {
        print $f "<E: Expr>";
    }
    print $f " {\n";

    # write fields
    foreach my $field (@fields) {
        my ($field_name, $field_type) = @$field;
        print $f "\t" . lc($field_name) . ": ";

        # if type is Expr write E
        # else write type
        if ($field_type eq "Expr") {
            print $f "E";
        } else {
            print $f $field_type;
        }
        print $f ",\n"
    }
    print $f "}\n\n"
}

# close file
close $f or warn $!;
exit 0;
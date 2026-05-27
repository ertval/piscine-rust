use markdown_to_html::markdown_to_html;

const EXAMPLE: &str = concat!(
    "# This is a nice converter\n",
    "\n",
    " ## It handle *all* titles\n",
    "\n",
    "## From # to ### with no problems\n",
    "\n",
    "### With attention to details ;)\n",
    "###With attention to details ;)\n",
    "\n",
    "> Blockquotes are handled too\n",
    ">if well formatted of course\n",
    "\n",
    "And **bold** and *italics* of course work as well.\n",
    "\n",
    "****\n",
    "\n",
    "**bold on\n",
    "multiple\n",
    "lines\n",
    "also**",
);

const EXPECTED: &str = concat!(
    "<h1>This is a nice converter</h1>\n",
    "\n",
    " <h2>It handle <em>all</em> titles</h2>\n",
    "\n",
    "<h2>From # to ### with no problems</h2>\n",
    "\n",
    "<h3>With attention to details ;)</h3>\n",
    "###With attention to details ;)\n",
    "\n",
    "<blockquote>Blockquotes are handled too</blockquote>\n",
    ">if well formatted of course\n",
    "\n",
    "And <strong>bold</strong> and <em>italics</em> of course work as well.\n",
    "\n",
    "<strong></strong>\n",
    "\n",
    "<strong>bold on\n",
    "multiple\n",
    "lines\n",
    "also</strong>",
);

fn main() {
    let output = markdown_to_html(EXAMPLE);
    println!("{output}");
    assert_eq!(output, EXPECTED);
}

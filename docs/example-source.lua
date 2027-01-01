-- For the pages under examples/: append the Markdown that the page is made from.

function Pandoc(doc)
  local f = assert(io.open(PANDOC_STATE.input_files[1], "r"))
  local text = f:read("a"):gsub("%s+$", "")
  f:close()
  doc.blocks:insert(pandoc.Header(2, "Source", pandoc.Attr("source")))
  doc.blocks:insert(pandoc.Para({ pandoc.Str("This page is made from this Markdown:") }))
  doc.blocks:insert(pandoc.CodeBlock(text, pandoc.Attr("", { "markdown" })))
  return doc
end

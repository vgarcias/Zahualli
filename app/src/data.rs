//! Built-in content: Insert panel objects, snippets, new-document templates and code hints.
//! All inserted code is written fresh for this app.

pub struct InsertItem {
    pub label: &'static str,
    pub icon: &'static str,
    /// Code to insert. `|` marks where the cursor goes; `{sel}` is replaced by the selection.
    pub code: &'static str,
    pub tip: &'static str,
}

pub struct InsertCategory {
    pub name: &'static str,
    pub items: &'static [InsertItem],
}

macro_rules! item {
    ($l:expr, $i:expr, $c:expr) => {
        InsertItem { label: $l, icon: $i, code: $c, tip: "" }
    };
    ($l:expr, $i:expr, $c:expr, $t:expr) => {
        InsertItem { label: $l, icon: $i, code: $c, tip: $t }
    };
}

pub const INSERT: &[InsertCategory] = &[
    InsertCategory {
        name: "HTML",
        items: &[
            item!("Div", "□", "<div id=\"|\">{sel}</div>", "Generic block container"),
            item!("Image", "🖼", "<img src=\"|\" alt=\"\">", "Ctrl+Alt+I"),
            item!("Paragraph", "¶", "<p>{sel}|</p>"),
            item!("Heading: H1", "H1", "<h1>{sel}|</h1>", "Ctrl+1"),
            item!("Heading: H2", "H2", "<h2>{sel}|</h2>", "Ctrl+2"),
            item!("Heading: H3", "H3", "<h3>{sel}|</h3>", "Ctrl+3"),
            item!("Heading: H4", "H4", "<h4>{sel}|</h4>", "Ctrl+4"),
            item!("Heading: H5", "H5", "<h5>{sel}|</h5>", "Ctrl+5"),
            item!("Heading: H6", "H6", "<h6>{sel}|</h6>", "Ctrl+6"),
            item!("Table", "⊞", "<table width=\"100%\" border=\"1\">\n  <tbody>\n    <tr>\n      <td>|</td>\n      <td>&nbsp;</td>\n      <td>&nbsp;</td>\n    </tr>\n    <tr>\n      <td>&nbsp;</td>\n      <td>&nbsp;</td>\n      <td>&nbsp;</td>\n    </tr>\n  </tbody>\n</table>", "Ctrl+Alt+T"),
            item!("Figure", "🖼", "<figure>\n  <img src=\"|\" alt=\"\">\n  <figcaption>Caption</figcaption>\n</figure>"),
            item!("Unordered List", "•", "<ul>\n  <li>|</li>\n</ul>"),
            item!("Ordered List", "1.", "<ol>\n  <li>|</li>\n</ol>"),
            item!("List Item", "·", "<li>{sel}|</li>"),
            item!("Hyperlink", "🔗", "<a href=\"|\">{sel}</a>", "Ctrl+Shift+L"),
            item!("Header", "▲", "<header>{sel}|</header>"),
            item!("Navigation", "☰", "<nav>\n  <ul>\n    <li><a href=\"#\">|Home</a></li>\n    <li><a href=\"#\">About</a></li>\n    <li><a href=\"#\">Contact</a></li>\n  </ul>\n</nav>"),
            item!("Main", "▣", "<main>{sel}|</main>"),
            item!("Aside", "⊟", "<aside>{sel}|</aside>"),
            item!("Article", "📰", "<article>{sel}|</article>"),
            item!("Section", "§", "<section>{sel}|</section>"),
            item!("Footer", "▼", "<footer>{sel}|</footer>"),
            item!("Meta", "m", "<meta name=\"|\" content=\"\">", "Goes in <head>"),
            item!("Keywords", "🔑", "<meta name=\"keywords\" content=\"|\">", "Goes in <head>"),
            item!("Description", "📝", "<meta name=\"description\" content=\"|\">", "Goes in <head>"),
            item!("Viewport", "📱", "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">", "Goes in <head>"),
            item!("Script", "{ }", "<script>\n  |\n</script>"),
            item!("Email Link", "✉", "<a href=\"mailto:|\">{sel}</a>"),
            item!("HTML5 Video", "🎬", "<video width=\"640\" height=\"360\" controls>\n  <source src=\"|\" type=\"video/mp4\">\n</video>"),
            item!("Canvas", "🎨", "<canvas id=\"|canvas\" width=\"300\" height=\"150\"></canvas>"),
            item!("HTML5 Audio", "🔊", "<audio controls>\n  <source src=\"|\" type=\"audio/mpeg\">\n</audio>"),
            item!("Plugin (embed)", "🔌", "<embed src=\"|\">"),
            item!("Rollover Image", "🔁", "<a href=\"#\"><img src=\"|\" alt=\"\" onmouseover=\"this.dataset.o=this.src;this.src='over.png'\" onmouseout=\"this.src=this.dataset.o\"></a>"),
            item!("IFrame", "🗖", "<iframe src=\"|\" width=\"600\" height=\"400\"></iframe>"),
            item!("Horizontal Rule", "―", "<hr>"),
            item!("Date", "📅", "{date}"),
            item!("Non-Breaking Space", "nb", "&nbsp;"),
            item!("Line Break", "br", "<br>"),
            item!("Left Quote", "“", "&ldquo;"),
            item!("Right Quote", "”", "&rdquo;"),
            item!("Em-Dash", "—", "&mdash;"),
            item!("En-Dash", "–", "&ndash;"),
            item!("Pound", "£", "&pound;"),
            item!("Euro", "€", "&euro;"),
            item!("Yen", "¥", "&yen;"),
            item!("Copyright", "©", "&copy;"),
            item!("Registered", "®", "&reg;"),
            item!("Trademark", "™", "&trade;"),
        ],
    },
    InsertCategory {
        name: "Form",
        items: &[
            item!("Form", "📋", "<form action=\"|\" method=\"post\">\n{sel}\n</form>"),
            item!("Text", "T", "<label for=\"textinput\">Text:</label>\n<input type=\"text\" name=\"textinput\" id=\"textinput\">|"),
            item!("Email", "@", "<label for=\"email\">Email:</label>\n<input type=\"email\" name=\"email\" id=\"email\">|"),
            item!("Password", "🔒", "<label for=\"password\">Password:</label>\n<input type=\"password\" name=\"password\" id=\"password\">|"),
            item!("Url", "🌐", "<label for=\"url\">Url:</label>\n<input type=\"url\" name=\"url\" id=\"url\">|"),
            item!("Tel", "☎", "<label for=\"tel\">Tel:</label>\n<input type=\"tel\" name=\"tel\" id=\"tel\">|"),
            item!("Search", "🔍", "<label for=\"search\">Search:</label>\n<input type=\"search\" name=\"search\" id=\"search\">|"),
            item!("Number", "#", "<label for=\"number\">Number:</label>\n<input type=\"number\" name=\"number\" id=\"number\">|"),
            item!("Range", "↔", "<label for=\"range\">Range:</label>\n<input type=\"range\" name=\"range\" id=\"range\" min=\"0\" max=\"100\">|"),
            item!("Color", "🎨", "<label for=\"color\">Color:</label>\n<input type=\"color\" name=\"color\" id=\"color\">|"),
            item!("Month", "📅", "<input type=\"month\" name=\"month\" id=\"month\">|"),
            item!("Week", "📅", "<input type=\"week\" name=\"week\" id=\"week\">|"),
            item!("Date", "📅", "<input type=\"date\" name=\"date\" id=\"date\">|"),
            item!("Time", "⏰", "<input type=\"time\" name=\"time\" id=\"time\">|"),
            item!("DateTime-Local", "🕓", "<input type=\"datetime-local\" name=\"datetime\" id=\"datetime\">|"),
            item!("Text Area", "≡", "<label for=\"textarea\">Text Area:</label>\n<textarea name=\"textarea\" id=\"textarea\">|</textarea>"),
            item!("Button", "□", "<input type=\"button\" name=\"button\" id=\"button\" value=\"Button|\">"),
            item!("Submit Button", "✔", "<input type=\"submit\" name=\"submit\" id=\"submit\" value=\"Submit|\">"),
            item!("Reset Button", "↺", "<input type=\"reset\" name=\"reset\" id=\"reset\" value=\"Reset|\">"),
            item!("File", "📁", "<label for=\"fileField\">File:</label>\n<input type=\"file\" name=\"fileField\" id=\"fileField\">|"),
            item!("Image Button", "🖼", "<input type=\"image\" name=\"imageField\" id=\"imageField\" src=\"|\" alt=\"\">"),
            item!("Hidden", "👁", "<input type=\"hidden\" name=\"hiddenField\" id=\"hiddenField\" value=\"|\">"),
            item!("Select", "▼", "<label for=\"select\">Select:</label>\n<select name=\"select\" id=\"select\">\n  <option>|Option 1</option>\n  <option>Option 2</option>\n</select>"),
            item!("Radio Button", "●", "<input type=\"radio\" name=\"radio\" id=\"radio\" value=\"radio\">\n<label for=\"radio\">Radio|</label>"),
            item!("Radio Button Group", "●●", "<p>\n  <label><input type=\"radio\" name=\"RadioGroup1\" value=\"radio\" id=\"RadioGroup1_0\">Radio</label><br>\n  <label><input type=\"radio\" name=\"RadioGroup1\" value=\"radio\" id=\"RadioGroup1_1\">Radio</label><br>\n</p>|"),
            item!("Checkbox", "☑", "<input type=\"checkbox\" name=\"checkbox\" id=\"checkbox\">\n<label for=\"checkbox\">Checkbox|</label>"),
            item!("Checkbox Group", "☑☑", "<p>\n  <label><input type=\"checkbox\" name=\"CheckboxGroup1\" value=\"checkbox\" id=\"CheckboxGroup1_0\">Checkbox</label><br>\n  <label><input type=\"checkbox\" name=\"CheckboxGroup1\" value=\"checkbox\" id=\"CheckboxGroup1_1\">Checkbox</label><br>\n</p>|"),
            item!("Fieldset", "□", "<fieldset>\n  <legend>|Legend</legend>\n{sel}\n</fieldset>"),
            item!("Label", "🏷", "<label>{sel}|</label>"),
        ],
    },
    InsertCategory {
        name: "Templates",
        items: &[
            item!("Editable Region", "✏", "<!-- TemplateBeginEditable name=\"|EditRegion\" -->{sel}<!-- TemplateEndEditable -->", "Part of a template pages can change"),
            item!("Optional Region", "?", "<!-- TemplateBeginIf cond=\"|OptionalRegion\" -->{sel}<!-- TemplateEndIf -->"),
            item!("Repeating Region", "⟳", "<!-- TemplateBeginRepeat name=\"|RepeatRegion\" -->{sel}<!-- TemplateEndRepeat -->"),
            item!("Editable Optional Region", "✏?", "<!-- TemplateBeginIf cond=\"OptionalRegion\" --><!-- TemplateBeginEditable name=\"|EditRegion\" -->{sel}<!-- TemplateEndEditable --><!-- TemplateEndIf -->"),
            item!("Repeating Table", "⊞⟳", "<table width=\"100%\" border=\"1\">\n  <!-- TemplateBeginRepeat name=\"|RepeatRegion\" -->\n  <tr>\n    <td><!-- TemplateBeginEditable name=\"EditRegion\" -->&nbsp;<!-- TemplateEndEditable --></td>\n  </tr>\n  <!-- TemplateEndRepeat -->\n</table>"),
        ],
    },
    InsertCategory {
        name: "Bootstrap Components",
        items: &[
            item!("Container", "□", "<div class=\"container\">{sel}|</div>"),
            item!("Container-Fluid", "□", "<div class=\"container-fluid\">{sel}|</div>"),
            item!("Grid Row with Column", "⊞", "<div class=\"row\">\n  <div class=\"col-md-6\">|</div>\n  <div class=\"col-md-6\"></div>\n</div>"),
            item!("Navbar", "☰", "<nav class=\"navbar navbar-expand-lg navbar-light bg-light\">\n  <div class=\"container-fluid\">\n    <a class=\"navbar-brand\" href=\"#\">|Brand</a>\n    <ul class=\"navbar-nav\">\n      <li class=\"nav-item\"><a class=\"nav-link active\" href=\"#\">Home</a></li>\n      <li class=\"nav-item\"><a class=\"nav-link\" href=\"#\">Link</a></li>\n    </ul>\n  </div>\n</nav>"),
            item!("Jumbotron / Hero", "★", "<div class=\"p-5 mb-4 bg-light rounded-3\">\n  <h1 class=\"display-5 fw-bold\">|Hello, world!</h1>\n  <p class=\"fs-4\">A short introduction.</p>\n  <a class=\"btn btn-primary btn-lg\" href=\"#\">Learn more</a>\n</div>"),
            item!("Button (primary)", "□", "<button type=\"button\" class=\"btn btn-primary\">|Primary</button>"),
            item!("Button (secondary)", "□", "<button type=\"button\" class=\"btn btn-secondary\">|Secondary</button>"),
            item!("Button Group", "□□", "<div class=\"btn-group\" role=\"group\">\n  <button type=\"button\" class=\"btn btn-secondary\">|Left</button>\n  <button type=\"button\" class=\"btn btn-secondary\">Middle</button>\n  <button type=\"button\" class=\"btn btn-secondary\">Right</button>\n</div>"),
            item!("Card", "🃏", "<div class=\"card\" style=\"width: 18rem;\">\n  <div class=\"card-body\">\n    <h5 class=\"card-title\">|Card title</h5>\n    <p class=\"card-text\">Some quick example text.</p>\n    <a href=\"#\" class=\"btn btn-primary\">Go somewhere</a>\n  </div>\n</div>"),
            item!("Alert", "⚠", "<div class=\"alert alert-warning\" role=\"alert\">|A simple warning alert.</div>"),
            item!("Badge", "●", "<span class=\"badge bg-primary\">|New</span>"),
            item!("Breadcrumbs", "›", "<nav aria-label=\"breadcrumb\">\n  <ol class=\"breadcrumb\">\n    <li class=\"breadcrumb-item\"><a href=\"#\">|Home</a></li>\n    <li class=\"breadcrumb-item active\">Library</li>\n  </ol>\n</nav>"),
            item!("Pagination", "« »", "<ul class=\"pagination\">\n  <li class=\"page-item\"><a class=\"page-link\" href=\"#\">|Previous</a></li>\n  <li class=\"page-item\"><a class=\"page-link\" href=\"#\">1</a></li>\n  <li class=\"page-item\"><a class=\"page-link\" href=\"#\">2</a></li>\n  <li class=\"page-item\"><a class=\"page-link\" href=\"#\">Next</a></li>\n</ul>"),
            item!("List Group", "≡", "<ul class=\"list-group\">\n  <li class=\"list-group-item\">|First item</li>\n  <li class=\"list-group-item\">Second item</li>\n</ul>"),
            item!("Form (Bootstrap)", "📋", "<form>\n  <div class=\"mb-3\">\n    <label for=\"email1\" class=\"form-label\">Email address</label>\n    <input type=\"email\" class=\"form-control\" id=\"email1\">|\n  </div>\n  <button type=\"submit\" class=\"btn btn-primary\">Submit</button>\n</form>"),
            item!("Responsive Image", "🖼", "<img src=\"|\" class=\"img-fluid\" alt=\"\">"),
            item!("Spinner", "◌", "<div class=\"spinner-border\" role=\"status\"><span class=\"visually-hidden\">Loading...</span></div>|"),
            item!("Accordion", "≡", "<div class=\"accordion\" id=\"accordion1\">\n  <div class=\"accordion-item\">\n    <h2 class=\"accordion-header\"><button class=\"accordion-button\" type=\"button\">|Item #1</button></h2>\n    <div class=\"accordion-collapse collapse show\"><div class=\"accordion-body\">Content</div></div>\n  </div>\n</div>"),
            item!("Tabs", "⊟", "<ul class=\"nav nav-tabs\">\n  <li class=\"nav-item\"><a class=\"nav-link active\" href=\"#\">|Active</a></li>\n  <li class=\"nav-item\"><a class=\"nav-link\" href=\"#\">Link</a></li>\n</ul>"),
            item!("Carousel", "↔", "<div id=\"carousel1\" class=\"carousel slide\">\n  <div class=\"carousel-inner\">\n    <div class=\"carousel-item active\"><img src=\"|\" class=\"d-block w-100\" alt=\"\"></div>\n  </div>\n</div>"),
        ],
    },
    InsertCategory {
        name: "jQuery Mobile",
        items: &[
            item!("Page", "📱", "<div data-role=\"page\" id=\"page\">\n  <div data-role=\"header\"><h1>|Header</h1></div>\n  <div data-role=\"content\">Content</div>\n  <div data-role=\"footer\"><h4>Footer</h4></div>\n</div>"),
            item!("List View", "≡", "<ul data-role=\"listview\">\n  <li><a href=\"#\">|Page</a></li>\n  <li><a href=\"#\">Page</a></li>\n</ul>"),
            item!("Collapsible Block", "▶", "<div data-role=\"collapsible\">\n  <h3>|Header</h3>\n  <p>Content</p>\n</div>"),
            item!("Flip Switch", "↔", "<select name=\"flipswitch\" data-role=\"slider\"><option value=\"off\">Off</option><option value=\"on\">On</option></select>|"),
            item!("Slider", "↔", "<input type=\"range\" name=\"slider\" value=\"0\" min=\"0\" max=\"100\" data-highlight=\"true\">|"),
            item!("Button", "□", "<a href=\"#\" class=\"ui-btn\">|Button</a>"),
        ],
    },
    InsertCategory {
        name: "jQuery UI",
        items: &[
            item!("Accordion", "≡", "<div id=\"Accordion1\">\n  <h3><a href=\"#\">|Section 1</a></h3>\n  <div><p>Content 1</p></div>\n  <h3><a href=\"#\">Section 2</a></h3>\n  <div><p>Content 2</p></div>\n</div>"),
            item!("Tabs", "⊟", "<div id=\"Tabs1\">\n  <ul>\n    <li><a href=\"#tabs-1\">|Tab 1</a></li>\n    <li><a href=\"#tabs-2\">Tab 2</a></li>\n  </ul>\n  <div id=\"tabs-1\"><p>Content 1</p></div>\n  <div id=\"tabs-2\"><p>Content 2</p></div>\n</div>"),
            item!("Datepicker", "📅", "<input type=\"text\" id=\"Datepicker1\">|"),
            item!("Progressbar", "■", "<div id=\"Progressbar1\"></div>|"),
            item!("Dialog", "💬", "<div id=\"Dialog1\" title=\"|Dialog\">Content</div>"),
            item!("Autocomplete", "⌨", "<input type=\"text\" id=\"Autocomplete1\">|"),
            item!("Slider", "↔", "<div id=\"Slider1\"></div>|"),
            item!("Button", "□", "<button id=\"Button1\">|Button</button>"),
        ],
    },
    InsertCategory {
        name: "PHP",
        items: &[
            item!("Form Variables", "$_", "<?php $_POST['|']; ?>"),
            item!("URL Variables", "$_", "<?php $_GET['|']; ?>"),
            item!("Session Variables", "$_", "<?php $_SESSION['|']; ?>"),
            item!("Cookie Variables", "$_", "<?php $_COOKIE['|']; ?>"),
            item!("Include", "»", "<?php include('|'); ?>"),
            item!("Require", "»", "<?php require('|'); ?>"),
            item!("Code Block", "<?", "<?php |?>"),
            item!("Echo", "»", "<?php echo |; ?>"),
            item!("Comment", "//", "/* | */"),
            item!("If", "?", "<?php if (|) { ?>"),
            item!("Else", ":", "<?php } else { ?>"),
        ],
    },
];

pub struct Snippet {
    pub folder: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Text inserted before the selection.
    pub before: &'static str,
    /// Text inserted after the selection (wrap snippets).
    pub after: &'static str,
}

macro_rules! snip {
    ($f:expr, $n:expr, $d:expr, $b:expr) => {
        Snippet { folder: $f, name: $n, description: $d, before: $b, after: "" }
    };
    ($f:expr, $n:expr, $d:expr, $b:expr, $a:expr) => {
        Snippet { folder: $f, name: $n, description: $d, before: $b, after: $a }
    };
}

pub const SNIPPETS: &[Snippet] = &[
    snip!("HTML", "Lorem Ipsum paragraph", "Placeholder text paragraph", "<p>Lorem ipsum dolor sit amet, consectetur adipiscing elit. Integer nec odio. Praesent libero. Sed cursus ante dapibus diam.</p>"),
    snip!("HTML", "Favicon", "Link a site icon", "<link rel=\"icon\" href=\"favicon.ico\" type=\"image/x-icon\">"),
    snip!("HTML", "Mailto Link", "Email link", "<a href=\"mailto:name@example.com?subject=Hello\">", "</a>"),
    snip!("HTML", "Quick Form", "A small contact form", "<form action=\"\" method=\"post\">\n  <label for=\"name\">Name</label>\n  <input type=\"text\" id=\"name\" name=\"name\">\n  <label for=\"mail\">Email</label>\n  <input type=\"email\" id=\"mail\" name=\"mail\">\n  <label for=\"msg\">Message</label>\n  <textarea id=\"msg\" name=\"msg\"></textarea>\n  <button type=\"submit\">Send</button>\n</form>"),
    snip!("HTML", "Quick Table", "Table with header, body and footer", "<table>\n  <caption>Table caption</caption>\n  <thead>\n    <tr><th>Column 1</th><th>Column 2</th><th>Column 3</th></tr>\n  </thead>\n  <tbody>\n    <tr><td></td><td></td><td></td></tr>\n    <tr><td></td><td></td><td></td></tr>\n  </tbody>\n  <tfoot>\n    <tr><td colspan=\"3\"></td></tr>\n  </tfoot>\n</table>"),
    snip!("HTML", "Navigation Bar", "Simple list-based navigation", "<nav class=\"main-nav\">\n  <ul>\n    <li><a href=\"index.html\">Home</a></li>\n    <li><a href=\"about.html\">About</a></li>\n    <li><a href=\"services.html\">Services</a></li>\n    <li><a href=\"contact.html\">Contact</a></li>\n  </ul>\n</nav>"),
    snip!("HTML", "Pagination", "Page links", "<div class=\"pagination\">\n  <a href=\"#\">&laquo;</a>\n  <a href=\"#\" class=\"active\">1</a>\n  <a href=\"#\">2</a>\n  <a href=\"#\">3</a>\n  <a href=\"#\">&raquo;</a>\n</div>"),
    snip!("HTML", "General Meta Tags", "Charset, author and description", "<meta charset=\"utf-8\">\n<meta name=\"author\" content=\"\">\n<meta name=\"description\" content=\"\">"),
    snip!("HTML", "Meta Tags for Mobile", "Viewport and theme colour", "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta name=\"theme-color\" content=\"#ffffff\">"),
    snip!("HTML", "Meta Tags for SEO", "Title, description, robots", "<meta name=\"description\" content=\"\">\n<meta name=\"robots\" content=\"index, follow\">\n<link rel=\"canonical\" href=\"\">"),
    snip!("HTML", "Redirect Page", "Send visitors to another page", "<meta http-equiv=\"refresh\" content=\"0; url=https://example.com/\">"),
    snip!("HTML", "Back Button", "Go to the previous page", "<button type=\"button\" onclick=\"history.back()\">Back</button>"),
    snip!("HTML", "Phone & SMS Links", "Tap-to-call links", "<a href=\"tel:+10000000000\">Call us</a>\n<a href=\"sms:+10000000000\">Text us</a>"),
    snip!("HTML", "Text Box with Placeholder", "Input with hint text", "<input type=\"text\" placeholder=\"Type here...\">"),
    snip!("CSS", "Center Content", "Center a page's content", ".wrapper {\n  max-width: 960px;\n  margin: 0 auto;\n}"),
    snip!("CSS", "Center Background Image", "Cover and center", "body {\n  background: url(\"bg.jpg\") no-repeat center center fixed;\n  background-size: cover;\n}"),
    snip!("CSS", "Multiple Backgrounds", "Layer two backgrounds", ".box {\n  background: url(\"top.png\") no-repeat top, url(\"pattern.png\");\n}"),
    snip!("CSS", "Focus for Text Fields", "Highlight focused inputs", "input:focus, textarea:focus {\n  outline: 2px solid #2d7ff9;\n}"),
    snip!("CSS", "Fixed Footer", "Footer stuck to the bottom", "footer {\n  position: fixed;\n  left: 0;\n  bottom: 0;\n  width: 100%;\n}"),
    snip!("CSS", "Simple Reset", "Remove default spacing", "*, *::before, *::after {\n  box-sizing: border-box;\n  margin: 0;\n  padding: 0;\n}"),
    snip!("CSS", "Pointer for Clickable Elements", "Hand cursor", "a[href], button, input[type=\"submit\"], label {\n  cursor: pointer;\n}"),
    snip!("CSS", "Print Page Breaks", "Break before headings when printing", "@media print {\n  h2 { page-break-before: always; }\n}"),
    snip!("CSS", "Style an HR", "A subtle divider", "hr {\n  border: 0;\n  height: 1px;\n  background: #ccc;\n}"),
    snip!("CSS Effects", "Rounded Corners", "Round the corners", ".rounded {\n  border-radius: 8px;\n}"),
    snip!("CSS Effects", "Box Shadow", "Soft drop shadow", ".shadow {\n  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);\n}"),
    snip!("CSS Effects", "Inner Shadow", "Inset shadow", ".inner {\n  box-shadow: inset 0 0 10px rgba(0, 0, 0, 0.4);\n}"),
    snip!("CSS Effects", "Greyscale Image", "Black and white image", "img.grey {\n  filter: grayscale(100%);\n}"),
    snip!("CSS Effects", "Sepia Image", "Old-photo look", "img.sepia {\n  filter: sepia(100%);\n}"),
    snip!("CSS Effects", "Blur Text", "Blurred text", ".blur {\n  color: transparent;\n  text-shadow: 0 0 5px rgba(0, 0, 0, 0.5);\n}"),
    snip!("CSS Effects", "Drop Cap", "Large first letter", "p.drop::first-letter {\n  float: left;\n  font-size: 3em;\n  line-height: 1;\n  margin-right: 6px;\n}"),
    snip!("CSS Effects", "Rotate (3D)", "Rotate an element", ".rotate {\n  transform: rotateY(30deg);\n}"),
    snip!("CSS Effects", "Word Wrap", "Break long words", ".wrap {\n  overflow-wrap: break-word;\n}"),
    snip!("CSS Animation & Transitions", "Fade In", "Fade in on load", "@keyframes fadeIn {\n  from { opacity: 0; }\n  to { opacity: 1; }\n}\n.fade-in {\n  animation: fadeIn 1s ease-in;\n}"),
    snip!("CSS Animation & Transitions", "Pulse", "Gentle pulsing", "@keyframes pulse {\n  0%, 100% { transform: scale(1); }\n  50% { transform: scale(1.05); }\n}\n.pulse {\n  animation: pulse 2s infinite;\n}"),
    snip!("CSS Animation & Transitions", "Hover Transition", "Smooth colour change", "a {\n  transition: color 0.3s ease;\n}\na:hover {\n  color: #2d7ff9;\n}"),
    snip!("CSS Animation & Transitions", "Slide In", "Slide in from the left", "@keyframes slideIn {\n  from { transform: translateX(-100%); }\n  to { transform: translateX(0); }\n}\n.slide-in {\n  animation: slideIn 0.5s ease-out;\n}"),
    snip!("JavaScript", "Date Display", "Write today's date", "<script>\n  document.write(new Date().toLocaleDateString());\n</script>"),
    snip!("JavaScript", "Viewport Size", "Read the window size", "const w = window.innerWidth;\nconst h = window.innerHeight;\nconsole.log(w + ' x ' + h);"),
    snip!("JavaScript", "Get and Set a Cookie", "Cookie helpers", "function setCookie(name, value, days) {\n  const d = new Date();\n  d.setTime(d.getTime() + days * 864e5);\n  document.cookie = name + '=' + encodeURIComponent(value) + ';expires=' + d.toUTCString() + ';path=/';\n}\nfunction getCookie(name) {\n  const m = document.cookie.match('(^|;)\\\\s*' + name + '=([^;]*)');\n  return m ? decodeURIComponent(m[2]) : null;\n}"),
    snip!("JavaScript", "Document Ready", "Run code when the page is ready", "document.addEventListener('DOMContentLoaded', () => {\n  \n});"),
    snip!("JavaScript", "Random Number", "Random integer in a range", "function randomInt(min, max) {\n  return Math.floor(Math.random() * (max - min + 1)) + min;\n}"),
    snip!("JavaScript", "Sort Numbers", "Sort an array of numbers", "numbers.sort((a, b) => a - b);"),
    snip!("JavaScript", "Capitalize", "Capitalize the first letter", "function capitalize(s) {\n  return s.charAt(0).toUpperCase() + s.slice(1);\n}"),
    snip!("JavaScript", "Confirm Dialog", "Ask before continuing", "if (confirm('Are you sure?')) {\n  \n}"),
    snip!("JavaScript", "Celsius to Fahrenheit", "Temperature conversion", "function cToF(c) {\n  return c * 9 / 5 + 32;\n}"),
    snip!("JavaScript", "Area of a Circle", "Area calculation", "function circleArea(r) {\n  return Math.PI * r * r;\n}"),
    snip!("JavaScript", "Image Preloader", "Load images early", "['a.jpg', 'b.jpg'].forEach(src => { const i = new Image(); i.src = src; });"),
    snip!("PHP", "Copyright Year", "Current year automatically", "&copy; <?php echo date('Y'); ?>"),
    snip!("PHP", "Change Date Format", "Format a date", "<?php echo date('d/m/Y', strtotime($date)); ?>"),
    snip!("PHP", "Redirect", "Send to another page", "<?php header('Location: index.php'); exit; ?>"),
    snip!("PHP", "Escape Output", "Safe output", "<?php echo htmlspecialchars($value, ENT_QUOTES, 'UTF-8'); ?>"),
    snip!("Preprocessor", "Sass Variables", "Colour variables", "$primary: #2d7ff9;\n$text: #333;\n\nbody {\n  color: $text;\n}"),
    snip!("Preprocessor", "Sass Mixin", "Reusable rules", "@mixin center {\n  display: flex;\n  align-items: center;\n  justify-content: center;\n}\n.box {\n  @include center;\n}"),
    snip!("Preprocessor", "LESS Variables", "Colour variables", "@primary: #2d7ff9;\n\na {\n  color: @primary;\n}"),
    snip!("Preprocessor", "Sass Nesting", "Nested rules", "nav {\n  ul { list-style: none; }\n  a { text-decoration: none; }\n}"),
    snip!("Responsive Design", "Media Query: Phone", "Rules for small screens", "@media (max-width: 575px) {\n  \n}"),
    snip!("Responsive Design", "Media Query: Tablet", "Rules for medium screens", "@media (min-width: 576px) and (max-width: 991px) {\n  \n}"),
    snip!("Responsive Design", "Fluid Images", "Images never overflow", "img {\n  max-width: 100%;\n  height: auto;\n}"),
    snip!("Bootstrap", "Starter Grid", "Three equal columns", "<div class=\"container\">\n  <div class=\"row\">\n    <div class=\"col\">Column</div>\n    <div class=\"col\">Column</div>\n    <div class=\"col\">Column</div>\n  </div>\n</div>"),
    snip!("Bootstrap", "Alert (dismissible)", "Closable alert", "<div class=\"alert alert-info alert-dismissible fade show\" role=\"alert\">\n  Information message.\n  <button type=\"button\" class=\"btn-close\" data-bs-dismiss=\"alert\" aria-label=\"Close\"></button>\n</div>"),
    snip!("Bootstrap", "Card Group", "Cards side by side", "<div class=\"card-group\">\n  <div class=\"card\"><div class=\"card-body\"><h5 class=\"card-title\">Card</h5><p class=\"card-text\">Text</p></div></div>\n  <div class=\"card\"><div class=\"card-body\"><h5 class=\"card-title\">Card</h5><p class=\"card-text\">Text</p></div></div>\n</div>"),
    snip!("Bootstrap", "Modal", "Dialog window", "<div class=\"modal\" tabindex=\"-1\">\n  <div class=\"modal-dialog\">\n    <div class=\"modal-content\">\n      <div class=\"modal-header\"><h5 class=\"modal-title\">Title</h5></div>\n      <div class=\"modal-body\"><p>Body text.</p></div>\n      <div class=\"modal-footer\"><button type=\"button\" class=\"btn btn-primary\">Save</button></div>\n    </div>\n  </div>\n</div>"),
    snip!("Bootstrap", "Progress Bar", "Progress indicator", "<div class=\"progress\">\n  <div class=\"progress-bar\" role=\"progressbar\" style=\"width: 50%\">50%</div>\n</div>"),
    snip!("Bootstrap", "Toast", "Small notification", "<div class=\"toast show\" role=\"alert\">\n  <div class=\"toast-header\"><strong class=\"me-auto\">Notice</strong></div>\n  <div class=\"toast-body\">Hello!</div>\n</div>"),
];

pub const SNIPPET_FOLDERS: &[&str] = &[
    "Bootstrap", "CSS Animation & Transitions", "CSS Effects", "CSS", "HTML", "JavaScript", "PHP", "Preprocessor", "Responsive Design",
];

/// New document types (File > New).
pub const DOC_TYPES: &[(&str, &str)] = &[
    ("HTML", "html"),
    ("CSS", "css"),
    ("LESS", "less"),
    ("SCSS", "scss"),
    ("Sass", "sass"),
    ("JavaScript", "js"),
    ("JSON", "json"),
    ("PHP", "php"),
    ("XML", "xml"),
    ("SVG", "svg"),
    ("Text", "txt"),
    ("Template (HTML)", "dwt"),
];

pub fn blank_document(ext: &str, title: &str) -> String {
    match ext {
        "html" | "htm" | "dwt" => format!(
            "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{title}</title>\n</head>\n\n<body>\n</body>\n</html>\n"
        ),
        "css" | "less" | "scss" => "@charset \"utf-8\";\n/* CSS Document */\n\n".to_string(),
        "sass" => "// Sass Document\n\n".to_string(),
        "js" => "// JavaScript Document\n".to_string(),
        "json" => "{\n    \n}\n".to_string(),
        "php" => format!("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n</head>\n\n<body>\n<?php\n\n?>\n</body>\n</html>\n"),
        "xml" => "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n".to_string(),
        "svg" => "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"100\" viewBox=\"0 0 100 100\">\n</svg>\n".to_string(),
        _ => String::new(),
    }
}

/// Starter layouts offered in the New Document dialog.
pub const STARTERS: &[(&str, &str)] = &[
    ("Blank page", ""),
    ("Basic: header, content, footer", "basic"),
    ("Two columns with sidebar", "sidebar"),
    ("Bootstrap starter", "bootstrap"),
    ("Portfolio / landing page", "landing"),
];

pub fn starter(kind: &str, title: &str) -> String {
    let head = |extra: &str| format!("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{title}</title>\n{extra}</head>\n");
    match kind {
        "basic" => head("<style>\nbody {\n    font-family: Segoe UI, Helvetica, Arial, sans-serif;\n    margin: 0;\n    color: #333;\n}\nheader {\n    background-color: #2d3e50;\n    color: #ffffff;\n    padding: 24px;\n}\nmain {\n    padding: 24px;\n    max-width: 960px;\n    margin: 0 auto;\n}\nfooter {\n    background-color: #eeeeee;\n    padding: 16px;\n    text-align: center;\n}\n</style>\n") +
            "\n<body>\n<header>\n    <h1>Site Name</h1>\n</header>\n<main>\n    <h2>Welcome</h2>\n    <p>Start writing your content here.</p>\n</main>\n<footer>\n    <p>&copy; Your Name</p>\n</footer>\n</body>\n</html>\n",
        "sidebar" => head("<style>\nbody {\n    font-family: Segoe UI, Helvetica, Arial, sans-serif;\n    margin: 0;\n}\n.container {\n    display: flex;\n    gap: 24px;\n    padding: 24px;\n}\naside {\n    width: 240px;\n    background-color: #f2f4f7;\n    padding: 16px;\n}\nmain {\n    flex: 1;\n}\n</style>\n") +
            "\n<body>\n<div class=\"container\">\n    <aside>\n        <h3>Menu</h3>\n        <ul>\n            <li><a href=\"#\">Link one</a></li>\n            <li><a href=\"#\">Link two</a></li>\n        </ul>\n    </aside>\n    <main>\n        <h1>Page Title</h1>\n        <p>Main content goes here.</p>\n    </main>\n</div>\n</body>\n</html>\n",
        "bootstrap" => head("<link href=\"https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/css/bootstrap.min.css\" rel=\"stylesheet\">\n") +
            "\n<body>\n<div class=\"container\">\n    <div class=\"row\">\n        <div class=\"col-md-12\">\n            <h1>Hello, world!</h1>\n            <p>A Bootstrap starter page.</p>\n        </div>\n    </div>\n</div>\n<script src=\"https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/js/bootstrap.bundle.min.js\"></script>\n</body>\n</html>\n",
        "landing" => sample_page(title),
        _ => blank_document("html", title),
    }
}

/// The sample page shown on first start and in screenshots.
pub fn sample_page(title: &str) -> String {
    format!(r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
body {{
    font-family: Segoe UI, Helvetica, Arial, sans-serif;
    margin: 0;
    color: #2b2f36;
    background-color: #ffffff;
}}
header {{
    background-color: #1d2b3a;
    color: #ffffff;
    padding: 18px 32px;
}}
header nav a {{
    color: #cfe3ff;
    margin-right: 18px;
}}
.hero {{
    background-color: #2d7ff9;
    color: #ffffff;
    padding: 48px 32px;
    text-align: center;
}}
.hero h1 {{
    font-size: 40px;
    margin: 0 0 12px 0;
}}
.button {{
    background-color: #ffffff;
    color: #2d7ff9;
    padding: 10px 22px;
    border-radius: 6px;
}}
.features {{
    display: flex;
    gap: 20px;
    padding: 32px;
}}
.card {{
    background-color: #f3f6fa;
    border-radius: 10px;
    padding: 20px;
}}
footer {{
    background-color: #eef1f5;
    text-align: center;
    padding: 16px;
    font-size: 13px;
}}
@media (max-width: 600px) {{
    .features {{
        flex-direction: column;
    }}
}}
</style>
</head>

<body>
<header>
    <nav><a href="#">Home</a> <a href="#">Work</a> <a href="#">About</a> <a href="#">Contact</a></nav>
</header>
<section class="hero">
    <h1>Design. Code. Publish.</h1>
    <p>A fresh landing page made with Zahualli Web Studio.</p>
    <a class="button" href="#">Get started</a>
</section>
<section class="features">
    <div class="card">
        <h3>Live preview</h3>
        <p>See every change while you type, side by side with the code.</p>
    </div>
    <div class="card">
        <h3>Smart code</h3>
        <p>Colours, hints, auto-closing tags and quick formatting.</p>
    </div>
    <div class="card">
        <h3>Responsive</h3>
        <p>Check phone, tablet and desktop widths with one click.</p>
    </div>
</section>
<footer>
    <p>&copy; 2026 Your Studio. All rights reserved.</p>
</footer>
</body>
</html>
"##)
}

/// HTML tags offered by code hints.
pub const HTML_TAGS: &[&str] = &[
    "a", "abbr", "address", "area", "article", "aside", "audio", "b", "base", "blockquote", "body", "br",
    "button", "canvas", "caption", "cite", "code", "col", "colgroup", "data", "datalist", "dd", "del",
    "details", "dfn", "dialog", "div", "dl", "dt", "em", "embed", "fieldset", "figcaption", "figure",
    "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "head", "header", "hgroup", "hr", "html", "i",
    "iframe", "img", "input", "ins", "kbd", "label", "legend", "li", "link", "main", "map", "mark", "meta",
    "meter", "nav", "noscript", "object", "ol", "optgroup", "option", "output", "p", "picture", "pre",
    "progress", "q", "s", "samp", "script", "section", "select", "small", "source", "span", "strong",
    "style", "sub", "summary", "sup", "svg", "table", "tbody", "td", "template", "textarea", "tfoot", "th",
    "thead", "time", "title", "tr", "track", "u", "ul", "var", "video", "wbr",
];

pub const HTML_ATTRS: &[&str] = &[
    "id", "class", "style", "title", "lang", "href", "src", "alt", "width", "height", "type", "name",
    "value", "placeholder", "rel", "target", "action", "method", "for", "content", "charset", "role",
    "aria-label", "data-", "colspan", "rowspan", "disabled", "checked", "selected", "required",
    "readonly", "autoplay", "controls", "loop", "muted", "poster", "srcset", "sizes", "loading",
    "onclick", "onload", "onchange", "onsubmit", "tabindex", "hidden", "download", "media",
];

pub const CSS_VALUES: &[&str] = &[
    "auto", "none", "block", "inline", "inline-block", "flex", "grid", "absolute", "relative", "fixed",
    "sticky", "center", "left", "right", "bold", "normal", "italic", "hidden", "visible", "solid",
    "dashed", "dotted", "pointer", "inherit", "initial", "transparent", "cover", "contain", "no-repeat",
    "space-between", "space-around", "column", "row", "wrap", "uppercase", "lowercase", "underline",
];

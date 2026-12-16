use std::io::Write;

use crate::{
    errors::LovecovError,
    io::file_output::FileOutput,
    output::OutputGenerator,
    parser::{
        file_data::{FileData, FolderData},
        file_tree::FileTree,
    },
    utils::{escape_html::escape_html, percent::calc_percent},
};

pub struct HtmlOutput {
    file_out: FileOutput,
    use_bars: bool,
}

impl OutputGenerator for HtmlOutput {
    fn generate(&self, tree: &FileTree) -> Result<(), LovecovError> {
        let mut writer = self.file_out.open_write()?;
        writeln!(writer, "{}", HTML_TEMPLATE_START).map_err(|_| LovecovError::FileWrite)?;

        self.generate_html(&tree.root, &mut writer)
            .map_err(|_| LovecovError::FileWrite)?;
        writeln!(writer, "{}", HTML_TEMPLATE_END).map_err(|_| LovecovError::FileWrite)?;

        Ok(())
    }
}

impl HtmlOutput {
    pub fn new(file_out: FileOutput, use_bars: bool) -> Self {
        Self { file_out, use_bars }
    }

    fn generate_html(&self, folder: &FolderData, output: &mut dyn Write) -> Result<(), ()> {
        let mut folder_names: Vec<_> = folder.folders.keys().cloned().collect();
        folder_names.sort();

        for name in folder_names {
            let folder = folder.folders.get(&name).unwrap();

            writeln!(output, "<details>").map_err(|_| ())?;
            writeln!(output, r#"<summary class="row">"#).map_err(|_| ())?;
            writeln!(
                output,
                r#"<div class="name">{}</div>"#,
                escape_html(&folder.name)
            )
            .map_err(|_| ())?;
            self.write_line_data(output, folder.line_count, folder.line_hit_count)?;
            self.write_function_data(output, folder.function_count, folder.function_hit_count)?;
            writeln!(output, "</summary>").map_err(|_| ())?;
            self.generate_html(folder, output)?;
            writeln!(output, "</details>").map_err(|_| ())?;
        }

        let mut file_names: Vec<_> = folder.files.keys().cloned().collect();
        file_names.sort();

        for name in file_names {
            let file = folder.files.get(&name).unwrap();

            let details_object = Self::get_file_details_object(file);

            writeln!(output, r#"<div class="file row">"#).map_err(|_| ())?;
            writeln!(
                output,
                r#"<div class="name" onclick="showDetails({})">{}</div>"#,
                details_object,
                escape_html(&file.name)
            )
            .map_err(|_| ())?;
            self.write_line_data(output, file.line_count, file.line_hit_count)?;
            self.write_function_data(output, file.function_count, file.function_hit_count)?;
            writeln!(output, "</div>").map_err(|_| ())?;
        }

        Ok(())
    }

    fn get_file_details_object(file: &FileData) -> String {
        let funcs_missed: String = file
            .functions
            .iter()
            .filter(|f| f.execute_count == 0)
            .map(|f| format!("'{}'", f.name.clone()))
            .collect::<Vec<String>>()
            .join(",");

        let lines_missed: String = file
            .lines
            .iter()
            .filter(|l| l.execute_count == 0)
            .map(|l| l.number.to_string())
            .collect::<Vec<String>>()
            .join(",");

        let hit_total = file.line_hit_count + file.function_hit_count;
        let total = file.line_count + file.function_count;

        let percentage = calc_percent(hit_total as f32, total as f32);
        let color = Self::get_color_from_percent(percentage, total);

        let line_percent = calc_percent(file.line_hit_count as f32, file.line_count as f32);
        let line_color = Self::get_color_from_percent(line_percent, file.line_count);

        let func_percent = calc_percent(file.function_hit_count as f32, file.function_count as f32);
        let func_color = Self::get_color_from_percent(func_percent, file.function_count);

        let approx_file_lines = file.get_approximate_file_lines();

        format!(
            "{{name: '{}', lines_hit: {},
            line_total: {}, funcs_hit: {},
            func_total: {}, percentage: {},
            color_class: '{}', funcs_missed: [{}],
            path: '{}', lines_missed: [{}],
            line_color_class: '{}', approx_file_lines: {},
            func_color_class: '{}'}}",
            file.name,
            file.line_hit_count,
            file.line_count,
            file.function_hit_count,
            file.function_count,
            percentage,
            color,
            funcs_missed,
            file.path.join("/"),
            lines_missed,
            line_color,
            approx_file_lines,
            func_color
        )
    }

    fn write_line_data(
        &self,
        output: &mut dyn Write,
        lines_total: u32,
        lines_hit: u32,
    ) -> Result<(), ()> {
        let percentage = calc_percent(lines_hit as f32, lines_total as f32);
        let color = Self::get_color_from_percent(percentage, lines_total);

        writeln!(
            output,
            r#"<div class="data-record {}">{} / {}</div>"#,
            color, lines_hit, lines_total
        )
        .map_err(|_| ())?;

        if self.use_bars {
            writeln!(
                output,
                r#"<div class="data-record"><progress value={} min="0" max="100" class="progress {}" /></div>"#,
                percentage, color
            )
            .map_err(|_| ())?;
        } else {
            writeln!(
                output,
                r#"<div class="data-record {}">{:.2} %</div>"#,
                color, percentage
            )
            .map_err(|_| ())?;
        }

        Ok(())
    }

    fn write_function_data(
        &self,
        output: &mut dyn Write,
        functions_total: u32,
        functions_hit: u32,
    ) -> Result<(), ()> {
        let percentage = calc_percent(functions_hit as f32, functions_total as f32);
        let color = Self::get_color_from_percent(percentage, functions_total);

        writeln!(
            output,
            r#"<div class="data-record {}">{} / {}</div>"#,
            color, functions_hit, functions_total
        )
        .map_err(|_| ())?;

        if self.use_bars {
            writeln!(
                output,
                r#"<div class="data-record"><progress value={} min="0" max="100" class="progress {}" /></div>"#,
                percentage, color
            )
            .map_err(|_| ())?;
        } else {
            writeln!(
                output,
                r#"<div class="data-record {}">{:.2} %</div>"#,
                color, percentage
            )
            .map_err(|_| ())?;
        }

        Ok(())
    }

    fn get_color_from_percent(percent: f32, denominator: u32) -> String {
        if denominator == 0 {
            "non-existent".into()
        } else if percent >= 80.0 {
            "good".into()
        } else if percent >= 50.0 {
            "ok".into()
        } else {
            "bad".into()
        }
    }
}

const HTML_TEMPLATE_START: &str = r#"<!doctype html>
<html>
    <head>
        <title></title>
        <style>
            body {
                background-color: #252525;
                color: white;
                font-family: "Roboto";

                --good-color: #2dc937;
                --ok-color: #db7b2b;
                --bad-color: #cc3232;
                --grey-color: #c4c4c4;
                --blue-color: #06b6d4;
            }

            hr {
                margin-bottom: 2px;
            }

            details {
                margin-left: 20px;
            }

            summary {
                font-weight: bold;
                list-style: none;
                cursor: pointer;
            }

            details > summary::before {
                content: "+";
                color: var(--blue-color);
            }

            details[open] > summary::before {
                content: "-";
            }

            .wrapper {
                padding: 10px;
                width: calc(100% - 20px);
            }

            .wrapper > details:first-of-type {
                margin-left: 0;
            }

            .row {
                padding-top: 4px;
                display: flex;
                gap: 0.75rem;
                width: 100%;
                border-bottom: 1px solid grey;
                padding-bottom: 4px;
            }

            .name {
                flex-grow: 1;
            }

            .header {
                display: flex;
                width: 100%;
                gap: 0.75rem;
            }

            .data-record {
                width: 8.5rem;
                text-align: right;
            }

            .file > .name {
                padding-left: 40px;
            }

            .good {
                color: var(--good-color);
            }

            .ok {
                color: var(--ok-color);
            }

            .bad {
                color: var(--bad-color);
            }

            .non-existent {
                color: var(--grey-color);
            }

            .progress {
                max-width: 100px;
                background-color: transparent;
                border-radius: 4px;
                appearance: none;
                -webkit-appearance: none;
                border: 1px solid var(--grey-color);
                height: 18px;
            }

            @-moz-document url-prefix() {
              .progress {
                height: 16px;
              }
            }

            .progress::-webkit-progress-bar {
              background-color: transparent;
              border-radius: 4px;
            }

            .good.progress::-webkit-progress-value {
                background: var(--good-color);
                border-radius: 4px;
            }

            .good.progress::-moz-progress-bar {
                background: var(--good-color);
            }

            .ok.progress::-webkit-progress-value {
                background: var(--ok-color);
                border-radius: 4px;
            }

            .ok.progress::-moz-progress-bar {
                background: var(--ok-color);
            }

            .bad.progress::-webkit-progress-value {
                background: var(--bad-color);
                border-radius: 4px;
            }

            .bad.progress::-moz-progress-bar {
                background: var(--bad-color);
            }

            .file.row .name:hover {
                text-decoration: underline;
                color: var(--blue-color);
                cursor: pointer;
            }

            .modal {
                background-color: #323232;
                border-color: var(--grey-color);
                border-radius: 8px;
                border-width: 2px;
                min-width: 20rem;
                min-height: 15rem;
                width: 30rem;
                max-height: 80%;
                max-width: 80%;
                color: white;
                font-family: "Roboto";
            }

            .modal[open] {
                display: flex;
                flex-direction: column;
                gap: 0.5rem;
            }

            .modal[open] .file-name {
                font-weight: bold;
                font-size: 16pt;
            }

            .modal[open] .file-path {
                color: var(--grey-color);
            }

            .modal[open] .title {
                font-weight: bold;
                font-size: 14pt;
                margin-top: 10px;
            }

            .modal[open] .stats {
                width: 100%;
                display: flex;
                flex-direction: column;
                align-items: center;
                gap: 0.5rem;
            }

            .modal[open] .stats .bar {
                width: 100%;
                display: flex;
                flex-direction: row;
                gap: 0.5rem;
                justify-content: center;
            }

            .modal[open] .stats .numerical {
                width: 100%;
                display: flex;
                flex-direction: row;
                justify-content: space-around;
                gap: 0.5rem;
                font-weight: bold;
            }

            .modal[open] .stats .numerical .lines::before {
                content: "Lines:";
                margin-right: 10px;
            }

            .modal[open] .stats .numerical .funcs::before {
                content: "Funcs:";
                margin-right: 10px;
            }

            .modal[open] .missed-lines .visual-missed-lines {
                background-color: #1e1e1e;
            }

            .modal[open] .missed-lines .visual-missed-line {
                display: flex;
                flex-direction: row;
                gap: 0.25rem;
            }

            .modal[open]
                .missed-lines
                .visual-missed-lines
                .visual-missed-line
                .line-number {
                width: 2.5rem;
                border-right: solid var(--grey-color) 2px;
                color: var(--grey-color);
            }

            .modal[open]
                .missed-lines
                .visual-missed-lines
                .visual-missed-line
                .line-block {
                background-color: currentColor;
            }
        </style>
        <script>
            function showDetails(details) {
                const modal = document.getElementById("details-modal");
                modal.querySelector(".file-name").innerHTML = details.name;
                modal.querySelector(".file-path").innerHTML = details.path;
                modal.querySelector(".stats .bar .progress").value = details.percentage;
                console.log(details.color_class);
                modal.querySelector(".stats .bar .progress").className = `progress ${details.color_class}`;
                modal.querySelector(".stats .bar .percent").innerHTML =
                    `${details.percentage} %`;
                modal.querySelector(".stats .numerical .lines").innerHTML =
                    `${details.lines_hit} / ${details.line_total}`;
                modal.querySelector(".stats .numerical .lines").className = `lines ${details.line_color_class}`;
                modal.querySelector(".stats .numerical .funcs").innerHTML =
                    `${details.funcs_hit} / ${details.func_total}`;
                modal.querySelector(".stats .numerical .funcs").className = `funcs ${details.func_color_class}`;

                modal.querySelector(".missed-funcs").innerHTML = "";
                if (details.funcs_missed.length == 0) {
                    modal.querySelector(".missed-funcs").innerHTML = "None";
                } else {
                    const list = document.createElement("ul");

                    for (const item of details.funcs_missed) {
                        const listItem = document.createElement("li");
                        listItem.innerHTML = item;
                        list.appendChild(listItem);
                    }

                    modal.querySelector(".missed-funcs").appendChild(list);
                }

                modal.querySelector(".missed-lines").innerHTML = "";

                if (details.lines_missed.length == 0) {
                    modal.querySelector(".missed-lines").innerHTML = "None";
                } else {
                    const container = document.createElement("div");
                    container.className = "visual-missed-lines";

                    for (var i = 1; i < details.approx_file_lines + 1; i++) {
                        const isMissing = details.lines_missed.includes(i);
                        const color = isMissing ? 'bad' : 'good';

                        const lineGroup = document.createElement("div");
                        lineGroup.className = `visual-missed-line ${color}`;

                        const lineNumber = document.createElement("div");
                        lineNumber.className = "line-number";
                        lineNumber.innerHTML = i;
                        lineGroup.appendChild(lineNumber);

                        const lineBlock = document.createElement("div");
                        lineBlock.className = "line-block";
                        const randomSize =
                            Math.floor(Math.random() * (200 - 50 + 1)) + 50;
                        lineBlock.style = `width:${randomSize}px;`;
                        lineGroup.appendChild(lineBlock);

                        container.appendChild(lineGroup);
                    }

                    modal.querySelector(".missed-lines").appendChild(container);
                }

                modal.showModal();
            }
        </script>
    </head>
    <body>
    <dialog id="details-modal" class="modal" closedby="any">
        <div class="file-name"></div>
        <div class="file-path"></div>
        <hr style="width: calc(100% - 2px)" />
        <div class="stats">
            <div class="bar">
                <progress
                    value="{}"
                    min="0"
                    max="100"
                    class="progress"
                ></progress>
                <div class="percent"></div>
            </div>
            <div class="numerical">
                <div class="lines"></div>
                <div class="funcs"></div>
            </div>
        </div>
        <div class="title">Missed Functions</div>
        <div class="missed-funcs"></div>
        <div class="title">Missed Lines</div>
        <div class="missed-lines"></div>
    </dialog>
    <div class="wrapper">
        <div class="header">
            <div class="name">Name</div>
            <div class="data-record">Lines</div>
            <div class="data-record">Line Coverage</div>
            <div class="data-record">Functions</div>
            <div class="data-record">Function Coverage</div>
        </div>
        <hr />"#;

const HTML_TEMPLATE_END: &str = r#"</div>
    </body>
</html>"#;

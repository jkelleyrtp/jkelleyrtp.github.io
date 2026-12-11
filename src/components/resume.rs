use dioxus::prelude::*;

#[component]
pub fn Resume() -> Element {
    rsx! {
        section {
            class: "px-6 md:px-10 py-10",
            div { class: "mx-auto",
                div { class: "max-w-lg lg:max-w-2xl mx-auto mb-10 text-center",
                    h2 { class: "mt-2 mb-4 text-3xl leading-tight md:text-4xl md:leading-tight lg:text-3xl lg:leading-tight font-bold font-heading",
                        "Résumé"
                    }
                    p { class: "text-base leading-relaxed lg:text-l lg:leading-relaxed text-gray-500",
                        a {
                            href: "/jonathan_kelley_resume.pdf",
                            target: "_blank",
                            class: "text-blue-500 hover:text-blue-700",
                            "Click here to download PDF"
                        }
                    }
                }
                iframe {
                    class: "w-full",
                    src: "/jonathan_kelley_resume.pdf",
                    width: "100%",
                    height: "1200px",
                }
            }
        }
    }
}

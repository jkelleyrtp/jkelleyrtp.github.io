use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    rsx!(
        section { class: "py-12 md:py-16",
            div { class: "px-6 md:px-10 mx-auto",
                div { class: "max-w-2xl mx-auto text-center pb-8",
                    div { class: "mb-4",
                        span { class: "zed-badge",
                            span { class: "zed-badge-dot" }
                            "Acquired Founder · Dioxus -> Cognition"
                        }
                    }
                    h2 { class: "mt-2 mb-4 text-3xl leading-tight md:text-4xl md:leading-tight lg:text-5xl lg:leading-tight font-bold font-heading text-gray-900",
                        "Jonathan Kelley"
                    }
                    p { class: "mb-2 text-base leading-relaxed lg:text-xl lg:leading-relaxed text-gray-600",
                        "Founder of "
                        a {
                            href: "https://dioxuslabs.com",
                            class: "font-bold text-blue-600 hover:underline",
                            target: "_blank",
                            "Dioxus Labs (YC S23)"
                        }
                        " — acquired by "
                        a {
                            href: "https://cognition.ai",
                            class: "font-bold text-blue-600 hover:underline",
                            target: "_blank",
                            "Cognition"
                        }
                    }
                }
                div { class: "zed-divider py-8",
                    ul { class: "list-disc text-left pl-6 md:pl-12 space-y-2 text-gray-600 mx-auto max-w-screen-md",
                        li {
                            "Founded "
                            a {
                                href: "https://github.com/dioxuslabs",
                                class: "font-bold text-blue-600 hover:underline",
                                target: "_blank",
                                "Dioxus"
                            }
                            " to make cross-platform development easier in Rust; sold Dioxus Labs to "
                            a {
                                href: "https://cognition.ai",
                                class: "font-bold text-blue-600 hover:underline",
                                target: "_blank",
                                "Cognition"
                            }
                        }
                        li {
                            "Previously, Systems Engineer at "
                            a {
                                href: "https://cloudflare.com",
                                class: "font-bold text-blue-600 hover:underline",
                                target: "_blank",
                                "Cloudflare"
                            }
                        }
                        li {
                            "Previously, Fullstack Engineer at "
                            a {
                                href: "https://hash.ai",
                                class: "font-bold text-blue-600 hover:underline",
                                target: "_blank",
                                "HASH.ai"
                            }
                        }
                        li {
                            "Previously, Hardware Intern at "
                            a {
                                href: "https://www.nasa.gov/langley/",
                                class: "font-bold text-blue-600 hover:underline",
                                target: "_blank",
                                "NASA Langley Research Center"
                            }
                        }
                        li {
                            "Graduated with bachelor's in ECE at "
                            a {
                                href: "https://olin.edu",
                                class: "font-bold text-blue-600 hover:underline",
                                target: "_blank",
                                "Olin College of Engineering"
                            }
                        }
                    }
                }
                div { class: "zed-divider pt-8",
                    div { class: "zed-photo-frame mx-auto max-w-screen-md rounded-lg",
                        img {
                            class: "w-full object-cover rounded",
                            src: asset!("/public/images/profile_photo_2.jpg", AssetOptions::image().with_format(ImageFormat::Unknown)),
                            alt: "Jonathan Kelley"
                        }
                    }
                }
            }
        }
    )
}

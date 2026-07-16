#![no_std]
#![cfg_attr(no_std, no_main)]

extern crate alloc;

#[cfg(std)]
extern crate std;

use alloc::string::String;
use core::panic::PanicInfo;

use talc::{source::Claim, *};
use wgpu_examples::utils::panic_hook;

#[cfg(web_platform)]
use wasm_bindgen::prelude::*;

#[cfg_attr(std, expect(dead_code))]
#[cfg_attr(no_std, global_allocator)]
static TALC: TalcLock<spinning_top::RawSpinlock, Claim> = TalcLock::new(unsafe {
    const SIZE: usize = min_first_heap_size::<DefaultBinning>() + 500_000_000;
    static mut INITIAL_HEAP: [u8; SIZE] = [0; SIZE];
    Claim::array(&raw mut INITIAL_HEAP)
});

#[cfg_attr(std, expect(dead_code))]
#[cfg_attr(no_std, panic_handler)]
fn panic_handler(info: &PanicInfo<'_>) -> ! {
    panic_hook(info);
    loop {}
}

#[cfg_attr(web_platform, wasm_bindgen(start))]
pub fn main() {
    #[cfg(web_platform)]
    print_examples();

    let Some(example) = get_example_name() else {
        print_unknown_example(None);
        return;
    };

    let Some(found) = EXAMPLES.iter().find(|e| e.name == example) else {
        print_unknown_example(Some(example));
        return;
    };

    (found.function)();
}

struct ExampleDesc {
    name: &'static str,
    function: fn(),
    #[cfg_attr(not(web_platform), expect(dead_code))]
    webgl: bool,
    #[cfg_attr(not(web_platform), expect(dead_code))]
    webgpu: bool,
}

const EXAMPLES: &[ExampleDesc] = &[
    ExampleDesc {
        name: "big_compute_buffers",
        function: wgpu_examples::big_compute_buffers::main,
        webgl: false,  // Native only example
        webgpu: false, // Native only example
    },
    ExampleDesc {
        name: "boids",
        function: wgpu_examples::boids::main,
        webgl: false, // No compute
        webgpu: true,
    },
    ExampleDesc {
        name: "cube",
        function: wgpu_examples::cube::main,
        webgl: false,
        webgpu: true,
    },
    ExampleDesc {
        name: "mipmap",
        function: wgpu_examples::mipmap::main,
        webgl: false,
        webgpu: true,
    },
    ExampleDesc {
        name: "msaa_line",
        function: wgpu_examples::msaa_line::main,
        webgl: false,
        webgpu: true,
    },
    ExampleDesc {
        name: "multiple_render_targets",
        function: wgpu_examples::multiple_render_targets::main,
        webgl: false,
        webgpu: true,
    },
    ExampleDesc {
        name: "shadow",
        function: wgpu_examples::shadow::main,
        webgl: false,
        webgpu: true,
    },
    ExampleDesc {
        name: "srgb_blend",
        function: wgpu_examples::srgb_blend::main,
        webgl: false,
        webgpu: true,
    },
    ExampleDesc {
        name: "stencil_triangles",
        function: wgpu_examples::stencil_triangles::main,
        webgl: false,
        webgpu: true,
    },
    ExampleDesc {
        name: "water",
        function: wgpu_examples::water::main,
        webgl: false, // No RODS
        webgpu: true,
    },
    ExampleDesc {
        name: "ray_aabb_compute",
        function: wgpu_examples::ray_aabb_compute::main,
        webgl: false,
        webgpu: false,
    },
    ExampleDesc {
        name: "ray_cube_compute",
        function: wgpu_examples::ray_cube_compute::main,
        webgl: false,  // No Ray-tracing extensions
        webgpu: false, // No Ray-tracing extensions (yet)
    },
    ExampleDesc {
        name: "mesh_shader",
        function: wgpu_examples::mesh_shader::main,
        webgl: false,
        webgpu: false,
    },
    ExampleDesc {
        name: "multiview",
        function: wgpu_examples::multiview::main,
        webgl: false,
        webgpu: false,
    },
];

fn get_example_name() -> Option<String> {
    cfg_select! {
        web_platform => {
            let query_string = web_sys::window()?.location().search().ok()?;

            wgpu_examples::framework::parse_url_query_string(&query_string, "example").map(String::from)
        }
        _ => {
            std::env::args().nth(1)
        }
    }
}

#[cfg(web_platform)]
fn print_examples() {
    use alloc::format;

    // Get the document, header, and body elements.
    let document = web_sys::window().unwrap().document().unwrap();

    for backend in ["webgl2", "webgpu"] {
        let ul = document
            .get_element_by_id(&format!("{backend}-list"))
            .unwrap();

        for example in EXAMPLES {
            if backend == "webgl2" && !example.webgl {
                continue;
            }
            if backend == "webgpu" && !example.webgpu {
                continue;
            }

            let link = document.create_element("a").unwrap();
            link.set_text_content(Some(example.name));
            link.set_attribute(
                "href",
                &format!("?backend={backend}&example={}", example.name),
            )
            .unwrap();
            link.set_class_name("example-link");

            let item = document.create_element("div").unwrap();
            item.append_child(&link).unwrap();
            item.set_class_name("example-item");
            ul.append_child(&item).unwrap();
        }
    }
}

#[cfg(web_platform)]
fn print_unknown_example(_result: Option<String>) {}

#[cfg(not(web_platform))]
fn print_unknown_example(result: Option<String>) {
    if let Some(example) = result {
        log::info!("Unknown example: {example}");
    } else {
        log::info!("Please specify an example as the first argument!");
    }

    log::info!("\nAvailable Examples:");
    for examples in EXAMPLES {
        log::info!("\t{}", examples.name);
    }
}

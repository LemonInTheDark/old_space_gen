use dmi::icon::IconState;
use dmi::icon::Icon;
use std::collections::HashMap;
use std::fs::File;
use std::iter::Map;
use dmi::dirs::Dirs;
use image::codecs::png;
use image::{imageops, RgbaImage};
use image::{DynamicImage};

fn main() { 
    let input_file = File::open("C:/Users/Lad/Downloads/space.dmi").unwrap();
    let output_file = &mut File::open("C:/Users/Lad/Downloads/space_parallax.dmi").unwrap();

    let input_dmi = match Icon::load(input_file) {
        Ok(val) => val,
        Err(_e) => {
            return
        }
    };
    let mut output_dmi = match Icon::load(output_file) {
        Ok(val) => val,
        Err(_e) => {
            return
        }
    }; 
    let space_icon_state = |x: u32, y: u32, z: u32| -> usize { (((x + y) ^ !(x * y) + z) % 25) as usize };
    // Dogggggg
    let get_icon_state = |states: &Vec<IconState>, state_name : String| -> Option<IconState> {
        for state in states {
            if state.name == state_name {
                return Some(state.clone())
            }
        }
        return None
    };

    let stringify_delay = |delay: Option<Vec<f32>>| -> String {
        return delay.unwrap_or(vec![1 as f32]).into_iter().map(|delay| format!("{delay}")).reduce(|acc, e|  format!("{acc}-{e}")).unwrap_or("1".to_string());
    };
    
    let size = 480 / 32;

    let mut states = vec![];
    let mut delays: HashMap<String, ((f32, f32), Vec<f32>)> = HashMap::new();
    let insert_delay  = |i_delay, i_range: (i32, i32), into: &mut HashMap<String, ((f32, f32), Vec<f32>)>| -> () {
        let delay = i_delay as f32;
        let range = (i_range.0 as f32, i_range.1 as f32);
        into.insert(format!("{delay}"), (range, vec![delay, delay, delay, delay]));
        
    };
    // Laying out what delays are acceptable because FOR SOME REASON 15 480x480 tiles is TOO MUCH???? 
    // JOKE'S ON YOU DUMBASS RENDER TARGETS!
    /*
    delays.insert("1".to_string(),  ((1 as f32, 2 as f32), vec![1 as f32]));
    insert_delay(21, (19, 26), &mut delays); // 19 -> 26
    insert_delay(29, (29, 31), &mut delays);
    insert_delay(37, (34, 37), &mut delays);
    insert_delay(43, (43, 46), &mut delays);
    */
    for state in 0..26 {
        let state_name = format!("{state}");
        let state = get_icon_state(&input_dmi.states, state_name).unwrap();
        let delay_hash = stringify_delay(state.delay.clone());
        if !delays.contains_key(&delay_hash) {
            let delay = state.delay.clone().unwrap_or(vec![1 as f32])[0] as i32;
            insert_delay(delay, (delay, delay), &mut delays);
        }
        states.push(state);
    }

    for (delay_string, ((range_floor, range_top), delay_numbers)) in delays {
        println!("{}", delay_string);
        let mut final_frames: Vec<image::ImageBuffer<image::Rgba<u8>, Vec<u8>>> = vec![];
        let frame_count = delay_numbers.len() as u32;
        for frame in 1..(frame_count + 1) {
            let mut slate = image::DynamicImage::new_rgba8(size * 32, size * 32);
            for x in 0..(size) {
                for y in 0..(size) {
                    let state = &states[space_icon_state(x, y, 1)];
                    let state_delay = state.delay.clone().unwrap_or(vec![1 as f32])[0];
                    if state_delay < range_floor || state_delay > range_top {
                        continue
                    }
                    println!("{} <= {}", state.frames, frame);
                    let frame_image = if frame <= state.frames {
                        state.get_image(&Dirs::SOUTH, frame).unwrap()
                    } else {
                        state.get_image(&Dirs::SOUTH, 1).unwrap()
                    };
                    imageops::replace(
                        &mut slate,
                        frame_image,
                        (x * 32).into(),
                        (y * 32).into(),
                    );
                }
            }
            final_frames.push(slate.to_rgba8());
        }   

        output_dmi.states.push(IconState { name: delay_string, dirs: 1, frames: frame_count, images: final_frames, delay: Some(delay_numbers), loop_flag: dmi::icon::Looping::Indefinitely, rewind: false, movement: false, hotspot: None, unknown_settings: None })
    }
    let save_file = &mut File::create("C:/Users/Lad/Downloads/space_parallax_output.dmi").unwrap();
    output_dmi.save(save_file).unwrap();
}

    

//! Measure binding, population construction and random native method calls.
mod timing;
mod workload;
use std::hint::black_box;
use timing::{Run, Stamp};
mod contract;
mod provider;
use contract as api;
fn main() {
    let (run, directory, methods, population) = Run::from_args();
    let loading = Stamp::now();
    let _ = directory;
    match methods {
        1 => {
            let loading = loading.elapsed();
            let preparing = Stamp::now();
            let objects: Vec<Box<dyn api::Methods1>> = (0..population)
                .map(|_| {
                    black_box(Box::new(provider::Provider::default()) as Box<dyn api::Methods1>)
                })
                .collect();
            black_box(&objects);
            let preparation = preparing.elapsed();
            eprintln!(
                "object_bytes={}, population_bytes={}",
                size_of::<Box<dyn api::Methods1>>(),
                objects.capacity() * size_of::<Box<dyn api::Methods1>>()
            );
            let input = workload::Inputs::new();
            run.measure(loading, preparation, |iterations| {
                input.run(
                    iterations,
                    population,
                    methods,
                    |index, method, value, text| {
                        let object = &objects[index];
                        match method {
                            0 => object.method0(value, text),
                            _ => unreachable!(),
                        }
                    },
                )
            });
        }
        4 => {
            let loading = loading.elapsed();
            let preparing = Stamp::now();
            let objects: Vec<Box<dyn api::Methods4>> = (0..population)
                .map(|_| {
                    black_box(Box::new(provider::Provider::default()) as Box<dyn api::Methods4>)
                })
                .collect();
            black_box(&objects);
            let preparation = preparing.elapsed();
            eprintln!(
                "object_bytes={}, population_bytes={}",
                size_of::<Box<dyn api::Methods4>>(),
                objects.capacity() * size_of::<Box<dyn api::Methods4>>()
            );
            let input = workload::Inputs::new();
            run.measure(loading, preparation, |iterations| {
                input.run(
                    iterations,
                    population,
                    methods,
                    |index, method, value, text| {
                        let object = &objects[index];
                        match method {
                            0 => object.method0(value, text),
                            1 => object.method1(value, text),
                            2 => object.method2(value, text),
                            3 => object.method3(value, text),
                            _ => unreachable!(),
                        }
                    },
                )
            });
        }
        16 => {
            let loading = loading.elapsed();
            let preparing = Stamp::now();
            let objects: Vec<Box<dyn api::Methods16>> = (0..population)
                .map(|_| {
                    black_box(Box::new(provider::Provider::default()) as Box<dyn api::Methods16>)
                })
                .collect();
            black_box(&objects);
            let preparation = preparing.elapsed();
            eprintln!(
                "object_bytes={}, population_bytes={}",
                size_of::<Box<dyn api::Methods16>>(),
                objects.capacity() * size_of::<Box<dyn api::Methods16>>()
            );
            let input = workload::Inputs::new();
            run.measure(loading, preparation, |iterations| {
                input.run(
                    iterations,
                    population,
                    methods,
                    |index, method, value, text| {
                        let object = &objects[index];
                        match method {
                            0 => object.method0(value, text),
                            1 => object.method1(value, text),
                            2 => object.method2(value, text),
                            3 => object.method3(value, text),
                            4 => object.method4(value, text),
                            5 => object.method5(value, text),
                            6 => object.method6(value, text),
                            7 => object.method7(value, text),
                            8 => object.method8(value, text),
                            9 => object.method9(value, text),
                            10 => object.method10(value, text),
                            11 => object.method11(value, text),
                            12 => object.method12(value, text),
                            13 => object.method13(value, text),
                            14 => object.method14(value, text),
                            15 => object.method15(value, text),
                            _ => unreachable!(),
                        }
                    },
                )
            });
        }
        64 => {
            let loading = loading.elapsed();
            let preparing = Stamp::now();
            let objects: Vec<Box<dyn api::Methods64>> = (0..population)
                .map(|_| {
                    black_box(Box::new(provider::Provider::default()) as Box<dyn api::Methods64>)
                })
                .collect();
            black_box(&objects);
            let preparation = preparing.elapsed();
            eprintln!(
                "object_bytes={}, population_bytes={}",
                size_of::<Box<dyn api::Methods64>>(),
                objects.capacity() * size_of::<Box<dyn api::Methods64>>()
            );
            let input = workload::Inputs::new();
            run.measure(loading, preparation, |iterations| {
                input.run(
                    iterations,
                    population,
                    methods,
                    |index, method, value, text| {
                        let object = &objects[index];
                        match method {
                            0 => object.method0(value, text),
                            1 => object.method1(value, text),
                            2 => object.method2(value, text),
                            3 => object.method3(value, text),
                            4 => object.method4(value, text),
                            5 => object.method5(value, text),
                            6 => object.method6(value, text),
                            7 => object.method7(value, text),
                            8 => object.method8(value, text),
                            9 => object.method9(value, text),
                            10 => object.method10(value, text),
                            11 => object.method11(value, text),
                            12 => object.method12(value, text),
                            13 => object.method13(value, text),
                            14 => object.method14(value, text),
                            15 => object.method15(value, text),
                            16 => object.method16(value, text),
                            17 => object.method17(value, text),
                            18 => object.method18(value, text),
                            19 => object.method19(value, text),
                            20 => object.method20(value, text),
                            21 => object.method21(value, text),
                            22 => object.method22(value, text),
                            23 => object.method23(value, text),
                            24 => object.method24(value, text),
                            25 => object.method25(value, text),
                            26 => object.method26(value, text),
                            27 => object.method27(value, text),
                            28 => object.method28(value, text),
                            29 => object.method29(value, text),
                            30 => object.method30(value, text),
                            31 => object.method31(value, text),
                            32 => object.method32(value, text),
                            33 => object.method33(value, text),
                            34 => object.method34(value, text),
                            35 => object.method35(value, text),
                            36 => object.method36(value, text),
                            37 => object.method37(value, text),
                            38 => object.method38(value, text),
                            39 => object.method39(value, text),
                            40 => object.method40(value, text),
                            41 => object.method41(value, text),
                            42 => object.method42(value, text),
                            43 => object.method43(value, text),
                            44 => object.method44(value, text),
                            45 => object.method45(value, text),
                            46 => object.method46(value, text),
                            47 => object.method47(value, text),
                            48 => object.method48(value, text),
                            49 => object.method49(value, text),
                            50 => object.method50(value, text),
                            51 => object.method51(value, text),
                            52 => object.method52(value, text),
                            53 => object.method53(value, text),
                            54 => object.method54(value, text),
                            55 => object.method55(value, text),
                            56 => object.method56(value, text),
                            57 => object.method57(value, text),
                            58 => object.method58(value, text),
                            59 => object.method59(value, text),
                            60 => object.method60(value, text),
                            61 => object.method61(value, text),
                            62 => object.method62(value, text),
                            63 => object.method63(value, text),
                            _ => unreachable!(),
                        }
                    },
                )
            });
        }
        _ => panic!("method count must be 1, 4, 16 or 64"),
    }
}

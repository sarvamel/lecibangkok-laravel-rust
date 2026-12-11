//! Integration tests for the package.

mod common;

use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn the_package_boots(_app: Application) {}

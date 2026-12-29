use std::marker::PhantomData;

use tao_macros::android_fn;

struct Env<'a> {
  _marker: &'a PhantomData<()>,
}
struct EnvUnowned<'a> {
  _marker: &'a PhantomData<()>,
}
enum Outcome<T, E> {
  Ok(T),
  Err(E),
  Panic(Box<dyn std::any::Any + Send + 'static>),
}
struct EnvOutcome<T, E> {
  outcome: Outcome<T, E>,
}
impl<T, E> EnvOutcome<T, E> {
  fn into_outcome(self) -> Outcome<T, E> {
    self.outcome
  }
}
impl<'a> EnvUnowned<'a> {
  fn with_env<F, T, E>(&mut self, f: F) -> EnvOutcome<T, E>
  where
    F: FnOnce(&mut Env<'a>) -> Result<T, E>,
  {
    let mut env = Env {
      _marker: &PhantomData,
    };
    let outcome = match f(&mut env) {
      Ok(value) => Outcome::Ok(value),
      Err(error) => Outcome::Err(error),
    };
    EnvOutcome { outcome }
  }
}
type JniError = ();
#[repr(C)]
struct JClass<'a> {
  _marker: &'a PhantomData<()>,
}

android_fn![com_example, tao_app, SomeClass, add, []];
unsafe fn add(_env: &mut Env<'_>, _class: JClass) -> Result<(), JniError> {
  Ok(())
}

android_fn![com_example, tao_app, SomeClass, add2, [i32, i32]];
unsafe fn add2(_env: &mut Env<'_>, _class: JClass, _a: i32, _b: i32) -> Result<(), JniError> {
  Ok(())
}

android_fn![com_example, tao_app, SomeClass, add3, [i32, i32], i32];
unsafe fn add3(_env: &mut Env<'_>, _class: JClass, a: i32, b: i32) -> Result<i32, JniError> {
  Ok(a + b)
}

android_fn![com_example, tao_app, SomeClass, add4, [], i32];
unsafe fn add4(_env: &mut Env<'_>, _class: JClass) -> Result<i32, JniError> {
  Ok(0)
}

android_fn![com_example, tao_app, SomeClass, add5, [], __VOID__];
unsafe fn add5(_env: &mut Env<'_>, _class: JClass) -> Result<(), JniError> {
  Ok(())
}

android_fn![com_example, tao_app, SomeClass, add6, [i32], __VOID__];
unsafe fn add6(_env: &mut Env<'_>, _class: JClass, _a: i32) -> Result<(), JniError> {
  Ok(())
}

fn __setup__() {}
fn __store_package_name__() {}
android_fn!(
  com_example,
  tao_app,
  SomeClass,
  add7,
  [i32, i32],
  __VOID__,
  [__setup__, main],
  __store_package_name__,
);
unsafe fn add7(
  _env: &mut Env<'_>,
  _class: JClass,
  _a: i32,
  _b: i32,
  _setup: fn(),
  _main: fn(),
) -> Result<(), JniError> {
  Ok(())
}

android_fn!(
  com_example,
  tao_app,
  SomeClass,
  add8,
  [i32, i32],
  i32,
  [],
  __store_package_name__,
);
unsafe fn add8(_env: &mut Env<'_>, _class: JClass, _a: i32, _b: i32) -> Result<i32, JniError> {
  Ok(0)
}

android_fn![
  com_example,
  tao_app,
  SomeClass,
  add10,
  [JClass<'local>, i32],
  JClass<'local>
];
unsafe fn add10<'local>(
  _env: &mut Env<'local>,
  _class: JClass<'local>,
  a: JClass<'local>,
  _b: i32,
) -> Result<JClass<'local>, JniError> {
  Ok(a)
}

fn main() {}

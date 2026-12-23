// The answer of something that can fail without throwing (reading an item copy):
// ok(value) or err(why). Check isOk() or isErr(), then read `value` or `error`.
// Both sides take the same arguments, so either can be called unasked; one side ignores them.
/* eslint-disable @typescript-eslint/no-unused-vars, n/handle-callback-err */
export type Result<T, E> = Ok<T, E> | Err<T, E>

class Ok<T, E> {
  constructor (readonly value: T) {}
  isOk (): this is Ok<T, E> { return true }
  isErr (): this is Err<T, E> { return false }
  andThen<U, F> (next: (value: T) => Result<U, F>): Result<U, E | F> { return next(this.value) }
  mapErr<F> (_change: (error: E) => F): Result<T, F> { return new Ok(this.value) }
  unwrapOr<U> (_other: U): T | U { return this.value }
  /** For tests: the value, or a throw. */
  _unsafeUnwrap (): T { return this.value }
}

class Err<T, E> {
  constructor (readonly error: E) {}
  isOk (): this is Ok<T, E> { return false }
  isErr (): this is Err<T, E> { return true }
  andThen<U, F> (_next: (value: T) => Result<U, F>): Result<U, E | F> { return new Err<U, E | F>(this.error) }
  mapErr<F> (change: (why: E) => F): Result<T, F> { return new Err(change(this.error)) }
  unwrapOr<U> (other: U): T | U { return other }
  _unsafeUnwrap (): T { throw new Error(`no value: ${JSON.stringify(this.error)}`) }
}

export const ok = <T, E = never>(value: T): Result<T, E> => new Ok(value)
export const err = <T = never, E = unknown>(error: E): Result<T, E> => new Err(error)

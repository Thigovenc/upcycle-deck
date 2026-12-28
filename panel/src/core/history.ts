/** Fixed-size history of readings, oldest first. Charts keep about two minutes of values. */
export class History {
  private readonly values: number[] = [];

  constructor(readonly capacity: number) {}

  push(value: number): void {
    this.values.push(value);
    if (this.values.length > this.capacity) this.values.shift();
  }

  toArray(): readonly number[] {
    return this.values;
  }

  get length(): number {
    return this.values.length;
  }
}

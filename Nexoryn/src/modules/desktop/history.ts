export class History {
  private head = 0;
  private length = 0;
  private samples = new Uint8Array(45);
  add(value: number) {
    this.samples[this.head] = Math.max(0, Math.min(100, Math.round(value)));
    this.head = (this.head + 1) % this.samples.length;
    this.length = Math.min(this.samples.length, this.length + 1);
  }
  values() {
    return Array.from(
      { length: this.length },
      (_, i) => this.samples[(this.head + this.samples.length - this.length + i) % this.samples.length],
    );
  }
}

export type Notice = { key: string; label: string; priority: number };
export class Notices {
  current?: Notice;
  queue: Notice[] = [];
  push(n: Notice) {
    this.queue = this.queue.filter((v) => v.key !== n.key);
    if (this.current?.key === n.key) {
      this.current = n;
      return true;
    }
    if (!this.current || n.priority > this.current.priority) {
      if (this.current) this.queue.unshift(this.current);
      this.current = n;
      this.queue.length = Math.min(5, this.queue.length);
      return true;
    }
    this.queue.push(n);
    this.queue.sort((a, b) => b.priority - a.priority);
    this.queue.length = Math.min(5, this.queue.length);
    return false;
  }
  next() {
    this.current = this.queue.shift();
    return this.current;
  }
}
export function islandState(notice: boolean, media: boolean, playing: boolean, icon: boolean) {
  return notice ? 'notice' : !media ? 'hidden' : icon ? 'icon' : playing ? 'compact' : 'idle';
}

import type { Directive } from 'vue'

const observers = new WeakMap<HTMLElement, ResizeObserver>()

// marks the element with `scroll-shadows` and toggles `can-scroll-left`/`can-scroll-right` on it, which utilities.css turns into edge shadows.
// The scrolling element is the table container of a DataTable, or else the first child (the shadows can't sit on the scrolling element itself, they would scroll with it)
export const scrollShadows: Directive<HTMLElement> = {
  mounted(root) {
    const container = root.querySelector<HTMLElement>('.p-datatable-table-container') ?? root.firstElementChild
    if (!container) return
    root.classList.add('scroll-shadows')
    const update = () => {
      root.classList.toggle('can-scroll-left', container.scrollLeft > 0)
      // -1 absorbs the sub-pixel rounding of scrollLeft on zoomed pages
      root.classList.toggle('can-scroll-right', container.scrollLeft + container.clientWidth < container.scrollWidth - 1)
    }
    container.addEventListener('scroll', update, { passive: true })
    // the container resizes with the viewport, the table with the rows loaded into it
    const observer = new ResizeObserver(update)
    observer.observe(container)
    for (const child of container.children) observer.observe(child)
    observers.set(root, observer)
  },
  unmounted(root) {
    observers.get(root)?.disconnect()
  },
}

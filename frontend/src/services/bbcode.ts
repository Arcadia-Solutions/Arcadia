import bbobHTML from '@bbob/html'
import presetHTML5 from '@bbob/preset-html5'
import DOMPurify from 'dompurify'
import { isEOL } from '@bbob/plugin-helper'
import { referrerPolicy } from '@/services/helpers'
import { URL_ATTRIBUTES } from '@/services/referrerPolicy'

// The unknown bbcode tags and the raw html go through bbob as html, so only what formats the text is kept:
// nothing that could cover the page, imitate its forms or reuse its classes and ids.
const ALLOWED_TAGS = (
  'a abbr b big blockquote br caption center code dd del details div dl dt em h1 h2 h3 h4 h5 h6 hr ' +
  'i img ins kbd li mark ol p pre q s small span strike strong sub summary sup table tbody td tfoot th thead tr tt u ul'
).split(' ')
const ALLOWED_ATTR = ['align', 'alt', 'colspan', 'height', 'href', 'rowspan', 'src', 'start', 'style', 'title', 'type', 'width']
// none of these can move the element nor load a url
const ALLOWED_STYLES = ['color', 'font-size', 'font-style', 'font-weight', 'text-align', 'text-decoration']

const sanitizeStyle = (element: HTMLElement) => {
  const styles = ALLOWED_STYLES.map((property) => [property, element.style.getPropertyValue(property)])
  element.removeAttribute('style')
  for (const [property, value] of styles) element.style.setProperty(property, value)
}

// v-html content is not compiled, so it misses the referrerpolicy the templates get at build time.
// DOMPurify strips any referrerpolicy from the input, this one is the only one the element gets.
DOMPurify.addHook('afterSanitizeAttributes', (node) => {
  if (node instanceof HTMLElement && node.hasAttribute('style')) sanitizeStyle(node)
  const urlAttribute = URL_ATTRIBUTES[node.nodeName.toLowerCase()]
  if (!urlAttribute) return
  const policy = referrerPolicy(node.getAttribute(urlAttribute))
  if (policy) node.setAttribute('referrerpolicy', policy)
})

export function parseBBCode(bbcode: string): string {
  if (!bbcode) return ''

  const html = bbobHTML(bbcode, [presetHTML5(), lineBreakPlugin()])

  // sanitize html to prevent xss attacks
  return DOMPurify.sanitize(html, { ALLOWED_TAGS, ALLOWED_ATTR, ALLOW_DATA_ATTR: false, ALLOW_ARIA_ATTR: false })
}

//TODO: properly type this function
// eslint-disable-next-line @typescript-eslint/no-explicit-any
const walk = (t: any) => {
  const tree = t

  if (Array.isArray(tree)) {
    for (let idx = 0; idx < tree.length; idx++) {
      const child = walk(tree[idx])
      if (Array.isArray(child)) {
        tree.splice(idx, 1, ...child)
        idx += child.length - 1
      } else {
        tree[idx] = child
      }
    }
  } else if (tree && typeof tree === 'object' && tree.content) {
    if (tree.disableLineBreakConversion) {
      // stop walk. children won't be parsed to have <br>
      return tree.tag ? tree : tree.content
    }
    walk(tree.content)
  }

  if (isEOL(tree)) {
    return [{ tag: 'br', content: null }, '\n']
  }

  return tree
}

export const lineBreakPlugin = () => {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  return (tree: any) => walk(tree)
}

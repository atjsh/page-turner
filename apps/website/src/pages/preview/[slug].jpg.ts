import { families, products } from '../../products';
import { preview } from '../../preview';

export const getStaticPaths = () => [...products, ...families].map(({ slug }) => ({ params: { slug } }));

export async function GET({ params: { slug } }: { params: { slug: string } }) {
  const family = families.find(item => item.slug === slug);
  const jpg = await preview(slug, family?.products.map(product => product.slug));
  return new Response(jpg, { headers: { 'Content-Type': 'image/jpeg' } });
}

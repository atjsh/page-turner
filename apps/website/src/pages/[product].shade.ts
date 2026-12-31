import { products } from '../products';
import { shade } from '../usdz';

export const getStaticPaths = () => products.map(({ slug, viewer }) => ({ params: { product: slug }, props: { still: viewer.still } }));
export const GET = ({ params, props }: { params: { product: string }; props: { still: Parameters<typeof shade>[1] } }) =>
  shade(params.product, props.still).then(bytes => new Response(bytes));

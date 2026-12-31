import { products } from '../products';
import { usdz } from '../usdz';

export const getStaticPaths = () => products.map(({ slug }) => ({ params: { product: slug } }));
export const GET = async ({ params }: { params: { product: string } }) => new Response(await usdz(params.product) as BodyInit);

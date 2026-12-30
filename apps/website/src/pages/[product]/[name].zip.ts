// The downloads of the guides, the same for all languages.
import { downloads, pack } from '../../manual/downloads';

export const getStaticPaths = () => downloads.map(({ slug, name, files }) => ({ params: { product: slug, name }, props: { files } }));
export const GET = ({ props }: { props: Pick<typeof downloads[number], 'files'> }) => new Response(pack(props.files()) as BodyInit);

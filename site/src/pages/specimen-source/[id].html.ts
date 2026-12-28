import type { APIRoute, GetStaticPaths } from 'astro';
import { previewDocument } from '../../components/press/specimen-html';
import { getSpecimens } from '../../components/press/specimens';

export const getStaticPaths: GetStaticPaths = () => getSpecimens('es').map(specimen => ({
  params: { id: specimen.id },
  props: { document: specimen.document },
}));

export const GET: APIRoute = ({ props }) => new Response(previewDocument(props.document), {
  headers: { 'Content-Type': 'text/html; charset=utf-8' },
});

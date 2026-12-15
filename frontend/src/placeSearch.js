export function normalizePlaces(data) {
  if (!Array.isArray(data?.features)) return []
  return data.features.slice(0, 5).flatMap(feature => {
    const coordinates = feature?.geometry?.coordinates
    if (feature?.geometry?.type !== 'Point' || !Array.isArray(coordinates)) return []
    const [longitude, latitude] = coordinates
    if (typeof latitude !== 'number' || typeof longitude !== 'number' || !Number.isFinite(latitude) || !Number.isFinite(longitude) || Math.abs(latitude) > 90 || Math.abs(longitude) > 180) return []
    const properties = feature.properties || {}
    const address = [properties.name, [properties.street, properties.housenumber].filter(Boolean).join(' '), properties.district, properties.city, properties.county, properties.state, properties.country]
      .filter(value => typeof value === 'string' && value.trim()).map(value => value.trim())
      .filter((value, index, all) => all.indexOf(value) === index)
    if (!address.length) return []
    const countryCode = typeof properties.countrycode === 'string' && /^[A-Za-z]{2}$/.test(properties.countrycode) ? properties.countrycode.toUpperCase() : null
    const country = typeof properties.country === 'string' ? properties.country.trim() : ''
    const locationLabel = address.filter(value => value !== country).join(', ').slice(0, 200) || address.join(', ').slice(0, 200)
    return [{ latitude, longitude, label: address.join(', '), locationLabel, countryCode, type: properties.type || properties.osm_value || '' }]
  })
}

export async function searchPlaces(query, { endpoint, signal, fetcher = fetch }) {
  const url = new URL(endpoint)
  if (url.protocol !== 'https:' && !(url.protocol === 'http:' && ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname))) throw new Error('El servicio de búsqueda debe usar HTTPS.')
  url.searchParams.set('q', query)
  url.searchParams.set('limit', '5')
  const response = await fetcher(url, { signal, credentials: 'omit', referrerPolicy: 'no-referrer' })
  if (response.status === 429) throw new Error('El servicio ha recibido demasiadas consultas. Espera un momento e inténtalo de nuevo.')
  if (!response.ok) throw new Error('El servicio de búsqueda no está disponible. Inténtalo de nuevo.')
  return normalizePlaces(await response.json())
}
